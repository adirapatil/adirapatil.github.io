struct BackdropUniforms {
  u0: vec4<f32>, // theme, time, camX, camY
  u1: vec4<f32>, // camZoom, worldW, worldH, viewportW
  u2: vec4<f32>, // viewportH, holeX, holeY, holeRadius
  u3: vec4<f32>, // flashNegative, flashPositive, reducedMotion, _pad
};

@group(0) @binding(0) var<uniform> uni: BackdropUniforms;

struct VsOut {
  @builtin(position) clipPos: vec4<f32>,
  @location(0) screenNorm: vec2<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) vid: u32) -> VsOut {
  let x = f32((vid << 1u) & 2u) * 2.0 - 1.0;
  let y = f32(vid & 2u) * 2.0 - 1.0;
  var out: VsOut;
  out.clipPos = vec4<f32>(x, y, 0.0, 1.0);
  out.screenNorm = vec2<f32>(x * 0.5 + 0.5, 0.5 - y * 0.5);
  return out;
}

fn hash21(p: vec2<f32>) -> f32 {
  var p3 = fract(vec3<f32>(p.x, p.y, p.x) * 0.1031);
  p3 += dot(p3, vec3<f32>(p3.y, p3.z, p3.x) + 33.33);
  return fract((p3.x + p3.y) * p3.z);
}

fn valueNoise(p: vec2<f32>) -> f32 {
  let i = floor(p);
  let f = fract(p);
  let u = f * f * (3.0 - 2.0 * f);
  let a = hash21(i);
  let b = hash21(i + vec2<f32>(1.0, 0.0));
  let c = hash21(i + vec2<f32>(0.0, 1.0));
  let d = hash21(i + vec2<f32>(1.0, 1.0));
  return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

fn renderParkTheme(
  worldPos: vec2<f32>,
  worldSize: vec2<f32>,
  holePos: vec2<f32>,
  holeRadius: f32,
  t: f32,
  reduced: f32
) -> vec3<f32> {
  // Radial gravity warp & vortex swirl around (holeX, holeY)
  let toHole = worldPos - holePos;
  let distToHole = length(toHole);
  let influenceR = max(holeRadius * 3.8, 95.0);
  var warped = worldPos;
  var vortexGlow = 0.0;

  if (distToHole > 0.001 && distToHole < influenceR) {
    let falloff = 1.0 - distToHole / influenceR;
    let swirlStrength = falloff * falloff * (1.0 - reduced * 0.72);
    let angle = swirlStrength * 0.65 * sin(t * 2.2 - distToHole * 0.04);
    let ca = cos(angle);
    let sa = sin(angle);
    let pulled = toHole * (1.0 - swirlStrength * 0.14);
    let rotated = vec2<f32>(
      pulled.x * ca - pulled.y * sa,
      pulled.x * sa + pulled.y * ca
    );
    warped = holePos + rotated;
    vortexGlow = falloff * falloff;
  }

  // Sunlit park grass base with mowed diagonal stripes
  let stripe = sin((warped.x + warped.y) * 0.032) * 0.5 + 0.5;
  var col = mix(vec3<f32>(0.21, 0.53, 0.27), vec3<f32>(0.25, 0.60, 0.31), stripe);

  // Subtle grass micro-texture
  let grassNoise = valueNoise(warped * 0.045);
  col += (grassNoise - 0.5) * 0.035;

  // Central sunlit stone plaza
  let center = worldSize * 0.5;
  let plazaDist = length(warped - center);
  let plazaMask = 1.0 - smoothstep(235.0, 255.0, plazaDist);
  let tileGrid = abs(fract(warped.x / 48.0) - 0.5) + abs(fract(warped.y / 48.0) - 0.5);
  let tileEdge = smoothstep(0.86, 0.96, tileGrid);
  let plazaCol = mix(vec3<f32>(0.84, 0.79, 0.68), vec3<f32>(0.73, 0.68, 0.58), tileEdge * 0.6);
  col = mix(col, plazaCol, plazaMask);

  // Asphalt ring road (rounded rectangle loop around park)
  let halfArena = worldSize * 0.5;
  let roadHalf = halfArena - vec2<f32>(250.0, 200.0);
  let dVec = abs(warped - center) - roadHalf;
  let boxDist = length(max(dVec, vec2<f32>(0.0))) + min(max(dVec.x, dVec.y), 0.0);
  let roadDist = abs(boxDist);
  let roadWidth = 68.0;
  let roadMask = 1.0 - smoothstep(roadWidth - 4.0, roadWidth + 4.0, roadDist);
  let curbMask = (1.0 - smoothstep(roadWidth + 2.0, roadWidth + 10.0, roadDist)) - roadMask;

  let asphalt = vec3<f32>(0.18, 0.21, 0.25) + (grassNoise - 0.5) * 0.025;
  col = mix(col, vec3<f32>(0.76, 0.75, 0.72), clamp(curbMask, 0.0, 1.0) * 0.85);
  col = mix(col, asphalt, roadMask);

  // Dashed lane centerline along the road
  let dashCoord = warped.x + warped.y;
  let dash = step(0.45, fract(dashCoord / 72.0));
  let centerLine = (1.0 - smoothstep(2.5, 5.0, roadDist)) * dash;
  col = mix(col, vec3<f32>(0.97, 0.82, 0.28), centerLine * roadMask);

  // Crosswalk dashes near cardinal axes
  let crossAxisX = 1.0 - smoothstep(24.0, 32.0, abs(warped.x - center.x));
  let crossAxisY = 1.0 - smoothstep(24.0, 32.0, abs(warped.y - center.y));
  let zebraX = step(0.5, fract(warped.x / 18.0)) * crossAxisX;
  let zebraY = step(0.5, fract(warped.y / 18.0)) * crossAxisY;
  let crossMask = max(zebraX, zebraY) * roadMask * (1.0 - smoothstep(roadWidth - 18.0, roadWidth - 6.0, roadDist));
  col = mix(col, vec3<f32>(0.94, 0.95, 0.96), crossMask * 0.72);

  // Vortex spiral streaks around Hungry Hole
  let angleToHole = atan2(toHole.y, toHole.x);
  let spiral = sin(angleToHole * 5.0 + distToHole * 0.075 - t * (3.5 - reduced * 2.5));
  let spiralMask = max(0.0, spiral) * vortexGlow;
  col = mix(col, vec3<f32>(0.11, 0.16, 0.25), vortexGlow * 0.42);
  col += vec3<f32>(0.22, 0.75, 0.96) * spiralMask * 0.18;

  // Warm sunlight radial gradient across world
  let sunDist = length(warped - center * 0.75) / max(worldSize.x, 1.0);
  col += vec3<f32>(0.12, 0.10, 0.04) * max(0.0, 1.0 - sunDist * 1.15);

  // Soft outer park fence boundary shading
  let inX = step(0.0, worldPos.x) * step(worldPos.x, worldSize.x);
  let inY = step(0.0, worldPos.y) * step(worldPos.y, worldSize.y);
  let inside = inX * inY;
  col = mix(col * 0.42 + vec3<f32>(0.05, 0.09, 0.08), col, inside);

  return col;
}

fn renderOceanTheme(
  worldPos: vec2<f32>,
  worldSize: vec2<f32>,
  holePos: vec2<f32>,
  t: f32,
  reduced: f32
) -> vec3<f32> {
  let motion = mix(1.0, 0.18, reduced);
  let depth01 = clamp(worldPos.y / max(worldSize.y, 1.0), 0.0, 1.0);

  // Deep ocean gradient from bright turquoise surface to abyssal blue
  let surfaceCol = vec3<f32>(0.06, 0.42, 0.58);
  let midCol = vec3<f32>(0.03, 0.22, 0.40);
  let deepCol = vec3<f32>(0.015, 0.08, 0.20);
  var col = mix(surfaceCol, midCol, smoothstep(0.0, 0.55, depth01));
  col = mix(col, deepCol, smoothstep(0.45, 1.0, depth01));

  // Diagonal animated god-rays descending from top
  let rayCoord = worldPos.x * 0.0085 + worldPos.y * 0.0032;
  let rayWave1 = sin(rayCoord * 6.0 + t * 0.7 * motion) * 0.5 + 0.5;
  let rayWave2 = sin(rayCoord * 11.0 - t * 0.45 * motion + 1.3) * 0.5 + 0.5;
  let godRays = pow(rayWave1 * rayWave2, 1.6) * (1.0 - depth01 * 0.85);
  col += vec3<f32>(0.16, 0.55, 0.68) * godRays * 0.42;

  // Shimmering water caustics (interference + noise)
  let cUv = worldPos * 0.016;
  let c1 = sin(cUv.x * 2.7 + t * 1.4 * motion + sin(cUv.y * 1.9 - t * 0.9 * motion));
  let c2 = sin(cUv.y * 2.5 - t * 1.2 * motion + cos(cUv.x * 2.1 + t * 0.8 * motion));
  let caustic = pow(clamp(1.0 - abs(c1 + c2) * 0.5, 0.0, 1.0), 4.0);
  col += vec3<f32>(0.22, 0.72, 0.86) * caustic * (1.0 - depth01 * 0.72) * 0.30;

  // Subtle player bioluminescent aura around (holeX, holeY)
  let playerDist = length(worldPos - holePos);
  let aura = exp(-playerDist * 0.0045);
  col += vec3<f32>(0.08, 0.28, 0.42) * aura * 0.35;

  // Sandy seabed silhouette with gentle dunes at bottom of world
  let dune = sin(worldPos.x * 0.006) * 26.0 + sin(worldPos.x * 0.015 + 1.2) * 12.0;
  let seabedY = worldSize.y * 0.89 + dune;
  let sandMask = smoothstep(seabedY - 12.0, seabedY + 14.0, worldPos.y);
  let sandTex = valueNoise(worldPos * 0.05) * 0.06;
  let sandCol = vec3<f32>(0.42, 0.36, 0.23) + vec3<f32>(sandTex, sandTex * 0.8, sandTex * 0.4);
  col = mix(col, sandCol, sandMask * 0.82);

  // World boundary dim
  let inX = step(0.0, worldPos.x) * step(worldPos.x, worldSize.x);
  let inY = step(0.0, worldPos.y) * step(worldPos.y, worldSize.y);
  col = mix(col * 0.45, col, inX * inY);

  return col;
}

fn renderNeonTheme(
  worldPos: vec2<f32>,
  worldSize: vec2<f32>,
  holePos: vec2<f32>,
  t: f32,
  reduced: f32
) -> vec3<f32> {
  let motion = mix(1.0, 0.15, reduced);
  let center = worldSize * 0.5;
  let norm = (worldPos - center) / max(worldSize * 0.5, vec2<f32>(1.0));

  // Deep cyber-space background
  var col = mix(vec3<f32>(0.03, 0.03, 0.09), vec3<f32>(0.08, 0.02, 0.16), clamp(abs(norm.y), 0.0, 1.0));

  // Twinkling starfield
  let starCell = floor(worldPos * 0.035);
  let starRnd = hash21(starCell);
  if (starRnd > 0.968) {
    let cellUv = fract(worldPos * 0.035) - 0.5;
    let dStar = length(cellUv);
    let twinkle = 0.65 + 0.35 * sin(t * (2.5 + starRnd * 3.0) * motion + starRnd * 40.0);
    let starGlow = smoothstep(0.28, 0.02, dStar) * twinkle;
    col += vec3<f32>(0.65, 0.88, 1.0) * starGlow * 0.85;
  }

  // Scrolling neon synth-grid
  let scrollOffset = vec2<f32>(0.0, t * 28.0 * motion);
  let gridUv = (worldPos + scrollOffset) / 80.0;
  let gridF = abs(fract(gridUv - 0.5) - 0.5);
  let lineDist = min(gridF.x, gridF.y);
  let minorLine = 1.0 - smoothstep(0.015, 0.045, lineDist);

  let majorUv = (worldPos + scrollOffset) / 320.0;
  let majorF = abs(fract(majorUv - 0.5) - 0.5);
  let majorDist = min(majorF.x, majorF.y);
  let majorLine = 1.0 - smoothstep(0.012, 0.038, majorDist);

  col += vec3<f32>(0.06, 0.38, 0.68) * minorLine * 0.42;
  col += vec3<f32>(0.78, 0.18, 0.88) * majorLine * 0.58;

  // Radial bloom around Neon Prism player craft
  let shipDist = length(worldPos - holePos);
  let shipBloom = exp(-shipDist * 0.0055);
  col += vec3<f32>(0.12, 0.52, 0.74) * shipBloom * 0.42;

  // Arena perimeter neon border
  let dEdgeX = min(worldPos.x, worldSize.x - worldPos.x);
  let dEdgeY = min(worldPos.y, worldSize.y - worldPos.y);
  let minEdge = min(dEdgeX, dEdgeY);
  let borderGlow = exp(-abs(minEdge) * 0.08);
  col += vec3<f32>(0.10, 0.88, 0.95) * borderGlow * 0.65;

  let inX = step(0.0, worldPos.x) * step(worldPos.x, worldSize.x);
  let inY = step(0.0, worldPos.y) * step(worldPos.y, worldSize.y);
  col = mix(col * 0.32 + vec3<f32>(0.05, 0.01, 0.04), col, inX * inY);

  return col;
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
  let theme = uni.u0.x;
  let t = uni.u0.y;
  let cam = vec2<f32>(uni.u0.z, uni.u0.w);
  let camZoom = max(uni.u1.x, 0.0001);
  let worldSize = vec2<f32>(uni.u1.y, uni.u1.z);
  let viewport = vec2<f32>(uni.u1.w, uni.u2.x);
  let holePos = vec2<f32>(uni.u2.y, uni.u2.z);
  let holeRadius = uni.u2.w;
  let flashNeg = clamp(uni.u3.x, 0.0, 1.0);
  let flashPos = clamp(uni.u3.y, 0.0, 1.0);
  let reduced = clamp(uni.u3.z, 0.0, 1.0);

  // Canonical Screen CSS px -> World projection
  let screenCss = in.screenNorm * viewport;
  let worldPos = (screenCss - viewport * 0.5) / camZoom + cam;

  var col = vec3<f32>(0.05, 0.07, 0.12);
  if (theme < 0.5) {
    col = renderParkTheme(worldPos, worldSize, holePos, holeRadius, t, reduced);
  } else if (theme < 1.5) {
    col = renderOceanTheme(worldPos, worldSize, holePos, t, reduced);
  } else {
    col = renderNeonTheme(worldPos, worldSize, holePos, t, reduced);
  }

  // Subtle score-event edge vignette pulses
  let centeredUv = in.screenNorm * 2.0 - 1.0;
  let edgeVig = smoothstep(0.45, 1.32, length(centeredUv));
  col = mix(col, vec3<f32>(0.12, 0.85, 0.52), edgeVig * flashPos * 0.36);
  col = mix(col, vec3<f32>(0.92, 0.16, 0.24), edgeVig * flashNeg * 0.45);

  return vec4<f32>(col, 1.0);
}
