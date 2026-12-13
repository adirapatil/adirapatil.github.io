import type { ParticleBurst, RenderInstance, RenderScene } from '../contracts';
import { MAX_CPU_PARTICLES, type RenderBackend, type ViewportSize } from './types';

interface CpuParticle {
  active: boolean;
  x: number;
  y: number;
  vx: number;
  vy: number;
  life: number;
  maxLife: number;
  size: number;
  r: number;
  g: number;
  b: number;
  a: number;
}

function clamp01(v: number): number {
  if (v <= 0) return 0;
  if (v >= 1) return 1;
  return v;
}

function rgbaCss(c: [number, number, number, number], alphaMul = 1): string {
  const r = Math.round(clamp01(c[0]) * 255);
  const g = Math.round(clamp01(c[1]) * 255);
  const b = Math.round(clamp01(c[2]) * 255);
  const a = clamp01(c[3] * alphaMul);
  return `rgba(${r},${g},${b},${a.toFixed(3)})`;
}

function drawRoundedRectPath(
  ctx: CanvasRenderingContext2D,
  x: number,
  y: number,
  w: number,
  h: number,
  r: number,
): void {
  const rad = Math.max(0, Math.min(r, w * 0.5, h * 0.5));
  ctx.beginPath();
  if (rad <= 0.1) {
    ctx.rect(x, y, w, h);
    return;
  }
  ctx.moveTo(x + rad, y);
  ctx.lineTo(x + w - rad, y);
  ctx.arcTo(x + w, y, x + w, y + rad, rad);
  ctx.lineTo(x + w, y + h - rad);
  ctx.arcTo(x + w, y + h, x + w - rad, y + h, rad);
  ctx.lineTo(x + rad, y + h);
  ctx.arcTo(x, y + h, x, y + h - rad, rad);
  ctx.lineTo(x, y + rad);
  ctx.arcTo(x, y, x + rad, y, rad);
  ctx.closePath();
}

export class Canvas2DFallback implements RenderBackend {
  public readonly mode = 'canvas2d' as const;

  private readonly canvas: HTMLCanvasElement;
  private readonly ctx: CanvasRenderingContext2D | null;
  private readonly particles: CpuParticle[];
  private particleCursor = 0;
  private rngState = 0x9e3779b9;

  constructor(canvas: HTMLCanvasElement) {
    this.canvas = canvas;
    this.ctx = canvas.getContext('2d');
    this.particles = Array.from({ length: MAX_CPU_PARTICLES }, () => ({
      active: false,
      x: 0,
      y: 0,
      vx: 0,
      vy: 0,
      life: 0,
      maxLife: 1,
      size: 4,
      r: 255,
      g: 255,
      b: 255,
      a: 1,
    }));
  }

  public resize(viewport: ViewportSize): void {
    const w = Math.max(1, Math.round(viewport.pixelWidth));
    const h = Math.max(1, Math.round(viewport.pixelHeight));
    if (this.canvas.width !== w) {
      this.canvas.width = w;
    }
    if (this.canvas.height !== h) {
      this.canvas.height = h;
    }
  }

  public render(scene: RenderScene, dt: number, viewport: ViewportSize): void {
    const ctx = this.ctx;
    if (!ctx || typeof ctx.setTransform !== 'function' || typeof ctx.clearRect !== 'function') {
      return;
    }

    const cssW = Math.max(1, viewport.cssWidth);
    const cssH = Math.max(1, viewport.cssHeight);
    const pxW = Math.max(1, viewport.pixelWidth);
    const pxH = Math.max(1, viewport.pixelHeight);

    if (this.canvas.width !== pxW) this.canvas.width = pxW;
    if (this.canvas.height !== pxH) this.canvas.height = pxH;

    const dprX = pxW / cssW;
    const dprY = pxH / cssH;

    ctx.save();
    ctx.setTransform(dprX, 0, 0, dprY, 0, 0);
    ctx.clearRect(0, 0, cssW, cssH);

    // 1. Backdrop (screen + world-space aligned)
    this.renderBackdrop(ctx, scene, cssW, cssH);

    // 2. World-space camera transform matching canonical projection
    const zoom = Math.max(0.0001, scene.camZoom);
    ctx.save();
    ctx.translate(cssW * 0.5, cssH * 0.5);
    ctx.scale(zoom, zoom);
    ctx.translate(-scene.camX, -scene.camY);

    // 3. Instanced SDF-equivalent primitives
    const instances = scene.instances;
    for (let i = 0; i < instances.length; i++) {
      this.drawInstance(ctx, instances[i], zoom);
    }

    // 4. CPU Particle pool (ingest + update + additive draw)
    const reduced = scene.backdrop.reducedMotion >= 0.5;
    if (scene.particleBursts.length > 0) {
      this.ingestBursts(scene.particleBursts, reduced);
    }
    this.updateAndDrawParticles(ctx, dt, reduced);

    ctx.restore(); // end world transform

    // 5. Score event vignette pulses
    const flashPos = clamp01(scene.backdrop.flashPositive);
    const flashNeg = clamp01(scene.backdrop.flashNegative);
    if (flashPos > 0.01) {
      this.drawVignette(ctx, cssW, cssH, `rgba(34, 211, 138, ${(flashPos * 0.34).toFixed(3)})`);
    }
    if (flashNeg > 0.01) {
      this.drawVignette(ctx, cssW, cssH, `rgba(239, 68, 68, ${(flashNeg * 0.42).toFixed(3)})`);
    }

    ctx.restore();
  }

  public destroy(): void {
    for (let i = 0; i < this.particles.length; i++) {
      this.particles[i].active = false;
    }
  }

  private nextRand(): number {
    let x = this.rngState;
    x ^= x << 13;
    x ^= x >>> 17;
    x ^= x << 5;
    this.rngState = x >>> 0;
    return (this.rngState & 0xffffff) / 0x1000000;
  }

  private ingestBursts(bursts: ParticleBurst[], reducedMotion: boolean): void {
    const countScale = reducedMotion ? 0.25 : 1.0;
    const speedScale = reducedMotion ? 0.25 : 1.0;

    for (let b = 0; b < bursts.length; b++) {
      const burst = bursts[b];
      if (burst.count <= 0) continue;
      const count = Math.max(1, Math.min(96, Math.round(burst.count * countScale)));

      for (let i = 0; i < count; i++) {
        const p = this.particles[this.particleCursor];
        this.particleCursor = (this.particleCursor + 1) % MAX_CPU_PARTICLES;

        const angle = (i / count) * Math.PI * 2 + (this.nextRand() - 0.5) * 0.7;
        const speed = burst.speed * speedScale * (0.45 + this.nextRand() * 0.85);
        const maxLife = reducedMotion
          ? 0.28 + this.nextRand() * 0.2
          : 0.42 + this.nextRand() * 0.48;

        p.active = true;
        p.x = burst.x + Math.cos(angle) * 2;
        p.y = burst.y + Math.sin(angle) * 2;
        p.vx = Math.cos(angle) * speed;
        p.vy = Math.sin(angle) * speed;
        p.life = maxLife;
        p.maxLife = maxLife;
        p.size = Math.max(1.5, burst.radius * (0.65 + this.nextRand() * 0.7));
        p.r = Math.round(clamp01(burst.color[0]) * 255);
        p.g = Math.round(clamp01(burst.color[1]) * 255);
        p.b = Math.round(clamp01(burst.color[2]) * 255);
        p.a = clamp01(burst.color[3]);
      }
    }
  }

  private updateAndDrawParticles(
    ctx: CanvasRenderingContext2D,
    dt: number,
    reducedMotion: boolean,
  ): void {
    const clampedDt = Math.max(0, Math.min(0.05, dt));
    const damping = Math.exp(-(reducedMotion ? 4.8 : 2.6) * clampedDt);

    ctx.save();
    ctx.globalCompositeOperation = 'lighter';

    for (let i = 0; i < this.particles.length; i++) {
      const p = this.particles[i];
      if (!p.active) continue;

      p.life -= clampedDt;
      if (p.life <= 0) {
        p.active = false;
        continue;
      }

      p.vx *= damping;
      p.vy *= damping;
      p.x += p.vx * clampedDt;
      p.y += p.vy * clampedDt;

      const life01 = clamp01(p.life / p.maxLife);
      const radius = p.size * (0.35 + 0.65 * life01);
      const alpha = p.a * life01;

      ctx.fillStyle = `rgba(${p.r},${p.g},${p.b},${(alpha * 0.35).toFixed(3)})`;
      ctx.beginPath();
      ctx.arc(p.x, p.y, radius * 1.6, 0, Math.PI * 2);
      ctx.fill();

      ctx.fillStyle = `rgba(${p.r},${p.g},${p.b},${alpha.toFixed(3)})`;
      ctx.beginPath();
      ctx.arc(p.x, p.y, radius * 0.85, 0, Math.PI * 2);
      ctx.fill();
    }

    ctx.restore();
  }

  private drawVignette(
    ctx: CanvasRenderingContext2D,
    cssW: number,
    cssH: number,
    edgeColor: string,
  ): void {
    const cx = cssW * 0.5;
    const cy = cssH * 0.5;
    const outerR = Math.hypot(cx, cy);
    const grad = ctx.createRadialGradient(cx, cy, outerR * 0.45, cx, cy, outerR);
    grad.addColorStop(0, 'rgba(0,0,0,0)');
    grad.addColorStop(1, edgeColor);
    ctx.fillStyle = grad;
    ctx.fillRect(0, 0, cssW, cssH);
  }

  private renderBackdrop(
    ctx: CanvasRenderingContext2D,
    scene: RenderScene,
    cssW: number,
    cssH: number,
  ): void {
    const b = scene.backdrop;
    const zoom = Math.max(0.0001, scene.camZoom);
    const worldW = Math.max(1, b.worldW);
    const worldH = Math.max(1, b.worldH);
    const reduced = b.reducedMotion >= 0.5;
    const motion = reduced ? 0.16 : 1.0;

    // Base fill outside world
    if (b.theme === 0) {
      ctx.fillStyle = '#1f4427';
    } else if (b.theme === 1) {
      const grad = ctx.createLinearGradient(0, 0, 0, cssH);
      grad.addColorStop(0, '#0f6a94');
      grad.addColorStop(0.55, '#073866');
      grad.addColorStop(1, '#041433');
      ctx.fillStyle = grad;
    } else {
      const grad = ctx.createLinearGradient(0, 0, 0, cssH);
      grad.addColorStop(0, '#080818');
      grad.addColorStop(1, '#140529');
      ctx.fillStyle = grad;
    }
    ctx.fillRect(0, 0, cssW, cssH);

    // Enter world coordinates for arena features
    ctx.save();
    ctx.translate(cssW * 0.5, cssH * 0.5);
    ctx.scale(zoom, zoom);
    ctx.translate(-scene.camX, -scene.camY);

    if (b.theme === 0) {
      // Hungry Hole sunlit park
      ctx.fillStyle = '#388e47';
      ctx.fillRect(0, 0, worldW, worldH);

      // Mowed grass stripes
      ctx.fillStyle = 'rgba(134, 239, 172, 0.09)';
      const step = 120;
      for (let x = -worldH; x < worldW + worldH; x += step) {
        ctx.beginPath();
        ctx.moveTo(x, 0);
        ctx.lineTo(x + step * 0.5, 0);
        ctx.lineTo(x + step * 0.5 - worldH, worldH);
        ctx.lineTo(x - worldH, worldH);
        ctx.closePath();
        ctx.fill();
      }

      // Asphalt ring road
      const marginX = Math.min(250, worldW * 0.2);
      const marginY = Math.min(200, worldH * 0.2);
      const roadW = worldW - marginX * 2;
      const roadH = worldH - marginY * 2;
      if (roadW > 80 && roadH > 80) {
        ctx.strokeStyle = '#c4c1b8';
        ctx.lineWidth = 146;
        drawRoundedRectPath(ctx, marginX, marginY, roadW, roadH, 90);
        ctx.stroke();

        ctx.strokeStyle = '#2f3640';
        ctx.lineWidth = 132;
        drawRoundedRectPath(ctx, marginX, marginY, roadW, roadH, 90);
        ctx.stroke();

        ctx.save();
        ctx.setLineDash([34, 28]);
        ctx.strokeStyle = '#f7d147';
        ctx.lineWidth = 6;
        drawRoundedRectPath(ctx, marginX, marginY, roadW, roadH, 90);
        ctx.stroke();
        ctx.restore();
      }

      // Central sunlit plaza
      ctx.fillStyle = '#d6cab0';
      ctx.beginPath();
      ctx.arc(worldW * 0.5, worldH * 0.5, 245, 0, Math.PI * 2);
      ctx.fill();
      ctx.strokeStyle = '#b9ad94';
      ctx.lineWidth = 6;
      ctx.stroke();

      // Vortex gravity pull rings around hole
      const infR = Math.max(b.holeRadius * 3.4, 90);
      const grad = ctx.createRadialGradient(
        b.holeX,
        b.holeY,
        Math.max(4, b.holeRadius * 0.5),
        b.holeX,
        b.holeY,
        infR,
      );
      grad.addColorStop(0, 'rgba(15, 23, 42, 0.45)');
      grad.addColorStop(0.5, 'rgba(56, 189, 248, 0.14)');
      grad.addColorStop(1, 'rgba(56, 189, 248, 0)');
      ctx.fillStyle = grad;
      ctx.beginPath();
      ctx.arc(b.holeX, b.holeY, infR, 0, Math.PI * 2);
      ctx.fill();
    } else if (b.theme === 1) {
      // Ocean god-rays
      ctx.save();
      for (let i = 0; i < 6; i++) {
        const sway = Math.sin(b.time * 0.55 * motion + i * 1.1) * 60;
        const rx = (worldW / 6) * i + 120 + sway;
        const rayGrad = ctx.createLinearGradient(rx, 0, rx + 180, worldH * 0.85);
        rayGrad.addColorStop(0, 'rgba(125, 211, 252, 0.18)');
        rayGrad.addColorStop(1, 'rgba(125, 211, 252, 0)');
        ctx.fillStyle = rayGrad;
        ctx.beginPath();
        ctx.moveTo(rx - 55, 0);
        ctx.lineTo(rx + 65, 0);
        ctx.lineTo(rx + 280, worldH * 0.9);
        ctx.lineTo(rx + 60, worldH * 0.9);
        ctx.closePath();
        ctx.fill();
      }
      ctx.restore();

      // Subtle caustic ribbons
      ctx.strokeStyle = 'rgba(103, 232, 249, 0.16)';
      ctx.lineWidth = 4;
      for (let r = 0; r < 5; r++) {
        const yBase = 120 + r * 170;
        ctx.beginPath();
        for (let x = 0; x <= worldW; x += 80) {
          const y =
            yBase +
            Math.sin(x * 0.008 + b.time * 1.2 * motion + r) * 22 +
            Math.cos(x * 0.015 - b.time * 0.8 * motion) * 10;
          if (x === 0) ctx.moveTo(x, y);
          else ctx.lineTo(x, y);
        }
        ctx.stroke();
      }

      // Sandy seabed
      ctx.fillStyle = 'rgba(120, 102, 65, 0.78)';
      ctx.beginPath();
      ctx.moveTo(0, worldH);
      for (let x = 0; x <= worldW; x += 60) {
        const y = worldH * 0.89 + Math.sin(x * 0.006) * 26 + Math.sin(x * 0.015 + 1.2) * 12;
        ctx.lineTo(x, y);
      }
      ctx.lineTo(worldW, worldH);
      ctx.closePath();
      ctx.fill();

      // Bioluminescent player aura
      const aura = ctx.createRadialGradient(b.holeX, b.holeY, 10, b.holeX, b.holeY, 260);
      aura.addColorStop(0, 'rgba(56, 189, 248, 0.16)');
      aura.addColorStop(1, 'rgba(56, 189, 248, 0)');
      ctx.fillStyle = aura;
      ctx.beginPath();
      ctx.arc(b.holeX, b.holeY, 260, 0, Math.PI * 2);
      ctx.fill();
    } else {
      // Neon Prism scrolling grid + stars
      const scrollY = (b.time * 28 * motion) % 80;
      ctx.strokeStyle = 'rgba(14, 165, 233, 0.22)';
      ctx.lineWidth = 1.5;
      for (let x = 0; x <= worldW; x += 80) {
        ctx.beginPath();
        ctx.moveTo(x, 0);
        ctx.lineTo(x, worldH);
        ctx.stroke();
      }
      for (let y = -scrollY; y <= worldH; y += 80) {
        if (y < 0) continue;
        ctx.beginPath();
        ctx.moveTo(0, y);
        ctx.lineTo(worldW, y);
        ctx.stroke();
      }

      const majorScroll = (b.time * 28 * motion) % 320;
      ctx.strokeStyle = 'rgba(217, 70, 239, 0.34)';
      ctx.lineWidth = 2.5;
      for (let x = 0; x <= worldW; x += 320) {
        ctx.beginPath();
        ctx.moveTo(x, 0);
        ctx.lineTo(x, worldH);
        ctx.stroke();
      }
      for (let y = -majorScroll; y <= worldH; y += 320) {
        if (y < 0) continue;
        ctx.beginPath();
        ctx.moveTo(0, y);
        ctx.lineTo(worldW, y);
        ctx.stroke();
      }

      // Deterministic starfield
      ctx.fillStyle = 'rgba(186, 230, 253, 0.72)';
      for (let s = 0; s < 56; s++) {
        const sx = ((s * 397 + 91) % 1000) * 0.001 * worldW;
        const sy = ((s * 613 + 47) % 1000) * 0.001 * worldH;
        const r = 1.2 + (s % 3) * 0.7;
        ctx.beginPath();
        ctx.arc(sx, sy, r, 0, Math.PI * 2);
        ctx.fill();
      }

      // Ship radial bloom
      const bloom = ctx.createRadialGradient(b.holeX, b.holeY, 8, b.holeX, b.holeY, 220);
      bloom.addColorStop(0, 'rgba(34, 211, 238, 0.22)');
      bloom.addColorStop(1, 'rgba(34, 211, 238, 0)');
      ctx.fillStyle = bloom;
      ctx.beginPath();
      ctx.arc(b.holeX, b.holeY, 220, 0, Math.PI * 2);
      ctx.fill();

      // Arena neon border
      ctx.strokeStyle = 'rgba(34, 211, 238, 0.75)';
      ctx.lineWidth = 5;
      ctx.strokeRect(0, 0, worldW, worldH);
    }

    ctx.restore();
  }

  private drawInstance(
    ctx: CanvasRenderingContext2D,
    inst: RenderInstance,
    zoom: number,
  ): void {
    const sx = Math.max(0.5, Math.abs(inst.scaleX));
    const sy = Math.max(0.5, Math.abs(inst.scaleY));
    const hasAccent = inst.accentColor[3] > 0.01;
    const minDim = Math.min(sx, sy);
    const strokeW = Math.max(1 / Math.max(zoom, 0.1), Math.min(4.5, minDim * 0.12));

    ctx.save();
    ctx.translate(inst.x, inst.y);
    if (inst.rotation !== 0) {
      ctx.rotate(inst.rotation);
    }

    const fill = rgbaCss(inst.color);
    const accent = rgbaCss(inst.accentColor);

    switch (inst.shape) {
      case 0: {
        // Circle / orb
        ctx.fillStyle = fill;
        ctx.beginPath();
        ctx.ellipse(0, 0, sx, sy, 0, 0, Math.PI * 2);
        ctx.fill();
        if (hasAccent) {
          ctx.strokeStyle = accent;
          ctx.lineWidth = strokeW;
          ctx.stroke();
        }
        break;
      }
      case 1: {
        // Ellipse / fish body with optional chomp mouth wedge (+X facing)
        ctx.fillStyle = fill;
        ctx.beginPath();
        if (inst.param0 > 0.01) {
          const mouthAng = clamp01(inst.param0) * 0.78;
          ctx.moveTo(-sx * 0.05, 0);
          ctx.ellipse(0, 0, sx, sy, 0, mouthAng, Math.PI * 2 - mouthAng);
          ctx.closePath();
        } else {
          ctx.ellipse(0, 0, sx, sy, 0, 0, Math.PI * 2);
        }
        ctx.fill();
        if (hasAccent) {
          ctx.strokeStyle = accent;
          ctx.lineWidth = strokeW;
          ctx.stroke();
        }
        break;
      }
      case 2: {
        // Rounded rectangle / building / barrier
        const radius = clamp01(inst.param0) * minDim;
        ctx.fillStyle = fill;
        drawRoundedRectPath(ctx, -sx, -sy, sx * 2, sy * 2, radius);
        ctx.fill();
        if (hasAccent) {
          ctx.strokeStyle = accent;
          ctx.lineWidth = strokeW;
          ctx.stroke();
        }
        break;
      }
      case 3: {
        // Ring / shockwave
        const ratio = inst.param0 <= 0.001 ? 0.14 : Math.max(0.03, Math.min(0.48, inst.param0));
        const thick = ratio * minDim;
        const rx = Math.max(0.5, sx - thick * 0.5);
        const ry = Math.max(0.5, sy - thick * 0.5);
        ctx.strokeStyle = fill;
        ctx.lineWidth = thick;
        ctx.beginPath();
        ctx.ellipse(0, 0, rx, ry, 0, 0, Math.PI * 2);
        ctx.stroke();
        if (hasAccent) {
          ctx.strokeStyle = rgbaCss(inst.accentColor, 0.55);
          ctx.lineWidth = Math.max(1, thick * 0.35);
          ctx.stroke();
        }
        break;
      }
      case 4: {
        // 4-point star / diamond / prism
        const w =
          inst.param0 <= 0.001
            ? 0.34
            : 0.24 + clamp01(inst.param0) * (0.5 - 0.24);
        ctx.fillStyle = fill;
        ctx.beginPath();
        ctx.moveTo(sx, 0);
        ctx.lineTo(w * sx, w * sy);
        ctx.lineTo(0, sy);
        ctx.lineTo(-w * sx, w * sy);
        ctx.lineTo(-sx, 0);
        ctx.lineTo(-w * sx, -w * sy);
        ctx.lineTo(0, -sy);
        ctx.lineTo(w * sx, -w * sy);
        ctx.closePath();
        ctx.fill();
        if (hasAccent) {
          ctx.strokeStyle = accent;
          ctx.lineWidth = strokeW;
          ctx.stroke();
          ctx.fillStyle = rgbaCss(inst.accentColor, 0.65);
          ctx.beginPath();
          ctx.ellipse(0, 0, sx * 0.24, sy * 0.24, 0, 0, Math.PI * 2);
          ctx.fill();
        }
        break;
      }
      case 5: {
        // Triangle / fin / spike pointing +X
        ctx.fillStyle = fill;
        ctx.beginPath();
        ctx.moveTo(sx, 0);
        ctx.lineTo(-sx, -sy);
        ctx.lineTo(-sx, sy);
        ctx.closePath();
        ctx.fill();
        if (hasAccent) {
          ctx.strokeStyle = accent;
          ctx.lineWidth = strokeW;
          ctx.stroke();
        }
        break;
      }
    }

    ctx.restore();
  }
}
