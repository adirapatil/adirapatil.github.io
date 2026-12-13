struct SceneUniforms {
  u0: vec4<f32>, // camX, camY, camZoom, viewportW
  u1: vec4<f32>, // viewportH, time, reducedMotion, _pad
};

@group(0) @binding(0) var<uniform> scene: SceneUniforms;

struct VsIn {
  @builtin(vertex_index) vid: u32,
  @location(0) posScale: vec4<f32>, // x, y, scaleX, scaleY
  @location(1) instMeta: vec4<f32>, // rotation, shape, param0, param1
  @location(2) color: vec4<f32>,    // r, g, b, a
  @location(3) accent: vec4<f32>,   // r, g, b, a
};

struct VsOut {
  @builtin(position) clipPos: vec4<f32>,
  @location(0) localPos: vec2<f32>,
  @location(1) scale: vec2<f32>,
  @location(2) shapeMeta: vec4<f32>, // shape, param0, param1, camZoom
  @location(3) color: vec4<f32>,
  @location(4) accent: vec4<f32>,
};

@vertex
fn vs_main(in: VsIn) -> VsOut {
  // 2 triangles forming quad [-1, 1]^2
  let quadIdx = in.vid % 6u;
  var corner = vec2<f32>(-1.0, -1.0);
  if (quadIdx == 1u) {
    corner = vec2<f32>(1.0, -1.0);
  } else if (quadIdx == 2u || quadIdx == 4u) {
    corner = vec2<f32>(1.0, 1.0);
  } else if (quadIdx == 5u) {
    corner = vec2<f32>(-1.0, 1.0);
  }

  let cam = vec2<f32>(scene.u0.x, scene.u0.y);
  let camZoom = max(scene.u0.z, 0.0001);
  let viewport = vec2<f32>(max(scene.u0.w, 1.0), max(scene.u1.x, 1.0));

  let scale = max(abs(in.posScale.zw), vec2<f32>(0.5));
  let aaPad = max(3.0 / camZoom, 0.12 * max(scale.x, scale.y));
  let paddedScale = scale + vec2<f32>(aaPad);

  let localPos = corner * paddedScale;
  let rot = in.instMeta.x;
  let c = cos(rot);
  let s = sin(rot);
  let worldOffset = vec2<f32>(
    localPos.x * c - localPos.y * s,
    localPos.x * s + localPos.y * c
  );
  let worldPos = in.posScale.xy + worldOffset;

  // Canonical World -> WebGPU NDC (Y-up)
  let ndcX = ((worldPos.x - cam.x) * camZoom) / (viewport.x * 0.5);
  let ndcY = -((worldPos.y - cam.y) * camZoom) / (viewport.y * 0.5);

  var out: VsOut;
  out.clipPos = vec4<f32>(ndcX, ndcY, 0.0, 1.0);
  out.localPos = localPos;
  out.scale = scale;
  out.shapeMeta = vec4<f32>(in.instMeta.y, in.instMeta.z, in.instMeta.w, camZoom);
  out.color = in.color;
  out.accent = in.accent;
  return out;
}

fn sdEllipseApprox(p: vec2<f32>, ab: vec2<f32>) -> f32 {
  let safeAb = max(ab, vec2<f32>(0.001));
  if (abs(safeAb.x - safeAb.y) < 0.01) {
    return length(p) - safeAb.x;
  }
  let q = p / safeAb;
  let k0 = length(q);
  if (k0 < 0.0001) {
    return -min(safeAb.x, safeAb.y);
  }
  let k1 = length(p / (safeAb * safeAb));
  return k0 * (k0 - 1.0) / max(k1, 0.00001);
}

fn sdRoundBox(p: vec2<f32>, b: vec2<f32>, r: f32) -> f32 {
  let rad = min(r, min(b.x, b.y));
  let q = abs(p) - (b - vec2<f32>(rad));
  return length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - rad;
}

fn sdSegment(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
  let pa = p - a;
  let ba = b - a;
  let h = clamp(dot(pa, ba) / max(dot(ba, ba), 0.00001), 0.0, 1.0);
  return length(pa - ba * h);
}

fn sdStar4(p: vec2<f32>, scale: vec2<f32>, waistParam: f32) -> f32 {
  let q = abs(p);
  let w = select(mix(0.24, 0.50, clamp(waistParam, 0.0, 1.0)), 0.34, waistParam <= 0.001);
  let a = vec2<f32>(scale.x, 0.0);
  let m = vec2<f32>(w * scale.x, w * scale.y);
  let b = vec2<f32>(0.0, scale.y);

  let d1 = sdSegment(q, a, m);
  let d2 = sdSegment(q, m, b);
  let d = min(d1, d2);

  let e1 = m - a;
  let s1 = (q.x - a.x) * e1.y - (q.y - a.y) * e1.x;
  let e2 = b - m;
  let s2 = (q.x - m.x) * e2.y - (q.y - m.y) * e2.x;
  let inside = (s1 <= 0.0) || (s2 <= 0.0);
  return select(d, -d, inside);
}

fn sdTriangle(p: vec2<f32>, p0: vec2<f32>, p1: vec2<f32>, p2: vec2<f32>) -> f32 {
  let e0 = p1 - p0;
  let e1 = p2 - p1;
  let e2 = p0 - p2;
  let v0 = p - p0;
  let v1 = p - p1;
  let v2 = p - p2;
  let pq0 = v0 - e0 * clamp(dot(v0, e0) / max(dot(e0, e0), 0.00001), 0.0, 1.0);
  let pq1 = v1 - e1 * clamp(dot(v1, e1) / max(dot(e1, e1), 0.00001), 0.0, 1.0);
  let pq2 = v2 - e2 * clamp(dot(v2, e2) / max(dot(e2, e2), 0.00001), 0.0, 1.0);
  let s = sign(e0.x * e2.y - e0.y * e2.x);
  let d = min(
    min(
      vec2<f32>(dot(pq0, pq0), s * (v0.x * e0.y - v0.y * e0.x)),
      vec2<f32>(dot(pq1, pq1), s * (v1.x * e1.y - v1.y * e1.x))
    ),
    vec2<f32>(dot(pq2, pq2), s * (v2.x * e2.y - v2.y * e2.x))
  );
  return -sqrt(d.x) * sign(d.y);
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
  let p = in.localPos;
  let scale = in.scale;
  let shape = i32(round(in.shapeMeta.x));
  let param0 = in.shapeMeta.y;
  let param1 = in.shapeMeta.z;
  let camZoom = in.shapeMeta.w;

  var sd = 0.0;
  if (shape == 0) {
    // Circle / orb
    sd = sdEllipseApprox(p, scale);
  } else if (shape == 1) {
    // Ellipse / fish body with optional chomp mouth wedge (+X facing)
    sd = sdEllipseApprox(p, scale);
    if (param0 > 0.01) {
      let mouthAng = clamp(param0, 0.0, 1.0) * 0.78;
      let hinge = p - vec2<f32>(-scale.x * 0.05, 0.0);
      let qAbs = vec2<f32>(hinge.x, abs(hinge.y));
      let n = vec2<f32>(-sin(mouthAng), cos(mouthAng));
      let dMouth = dot(qAbs, n);
      sd = max(sd, -dMouth);
    }
  } else if (shape == 2) {
    // Rounded rectangle / building / barrier
    let radius = clamp(param0, 0.0, 1.0) * min(scale.x, scale.y);
    sd = sdRoundBox(p, scale, radius);
  } else if (shape == 3) {
    // Ring / shockwave
    let ratio = select(clamp(param0, 0.03, 0.48), 0.14, param0 <= 0.001);
    let thick = ratio * min(scale.x, scale.y);
    let midScale = max(scale - vec2<f32>(thick * 0.5), vec2<f32>(0.5));
    sd = abs(sdEllipseApprox(p, midScale)) - thick * 0.5;
  } else if (shape == 4) {
    // 4-point star / diamond / prism
    sd = sdStar4(p, scale, param0);
  } else {
    // Triangle / fin / spike pointing +X
    sd = sdTriangle(
      p,
      vec2<f32>(scale.x, 0.0),
      vec2<f32>(-scale.x, -scale.y),
      vec2<f32>(-scale.x, scale.y)
    );
  }

  let fw = fwidth(sd);
  let aa = max(fw * 0.85, 0.75 / max(camZoom, 0.1));
  let fillAlpha = 1.0 - smoothstep(-aa, aa, sd);

  if (fillAlpha <= 0.001 && (in.accent.a <= 0.001 || sd > aa * 3.0)) {
    discard;
  }

  var rgb = in.color.rgb;
  var outAlpha = in.color.a * fillAlpha;

  let minDim = min(scale.x, scale.y);
  let borderWidth = clamp(minDim * 0.12, 1.0 / max(camZoom, 0.1), 4.5);

  if (shape == 0) {
    // Subtle 3D specular highlight on orbs/circles
    let normP = p / max(scale, vec2<f32>(0.001));
    let spec = exp(-dot(normP + vec2<f32>(0.32, 0.35), normP + vec2<f32>(0.32, 0.35)) * 4.2);
    rgb = mix(rgb, min(rgb + vec3<f32>(0.28), vec3<f32>(1.0)), spec * 0.45);
    if (in.accent.a > 0.01) {
      let rim = smoothstep(-borderWidth - aa, -borderWidth + aa, sd) * fillAlpha;
      rgb = mix(rgb, in.accent.rgb, rim * in.accent.a * 0.9);
    }
  } else if (shape == 1) {
    // Fish body stripe / gill accent + rim
    let normP = p / max(scale, vec2<f32>(0.001));
    let topShade = clamp(-normP.y * 0.35 + 0.1, -0.15, 0.25);
    rgb = clamp(rgb + vec3<f32>(topShade), vec3<f32>(0.0), vec3<f32>(1.0));
    if (in.accent.a > 0.01) {
      let stripe = exp(-pow((normP.x + 0.1 + sin(normP.y * 3.0 + param1) * 0.08) * 3.8, 2.0));
      let rim = smoothstep(-borderWidth - aa, -borderWidth + aa, sd);
      let accentMix = max(rim * 0.85, stripe * 0.38) * in.accent.a;
      rgb = mix(rgb, in.accent.rgb, accentMix);
    }
  } else if (shape == 2) {
    // Crisp bevel + accent border on rounded rect
    let normP = p / max(scale, vec2<f32>(0.001));
    let bevel = clamp((-normP.y - normP.x * 0.4) * 0.14, -0.1, 0.16);
    rgb = clamp(rgb + vec3<f32>(bevel), vec3<f32>(0.0), vec3<f32>(1.0));
    if (in.accent.a > 0.01) {
      let rim = smoothstep(-borderWidth - aa, -borderWidth + aa, sd) * fillAlpha;
      rgb = mix(rgb, in.accent.rgb, rim * in.accent.a * 0.9);
    }
  } else if (shape == 3) {
    // Ring outer glow with accent color
    if (in.accent.a > 0.01) {
      let glow = exp(-max(sd, 0.0) / max(minDim * 0.15, 2.0)) * in.accent.a;
      rgb = mix(in.accent.rgb, rgb, fillAlpha);
      outAlpha = max(outAlpha, glow * 0.55);
    }
  } else if (shape == 4) {
    // Prism / star luminous core
    let normDist = length(p / max(scale, vec2<f32>(0.001)));
    let coreGlow = exp(-normDist * normDist * 5.0) * clamp(0.45 + param1 * 0.55, 0.2, 1.0);
    if (in.accent.a > 0.01) {
      let rim = smoothstep(-borderWidth - aa, -borderWidth + aa, sd) * fillAlpha;
      rgb = mix(rgb, in.accent.rgb, max(coreGlow * 0.75, rim * 0.7) * in.accent.a);
    } else {
      rgb = min(rgb + vec3<f32>(coreGlow * 0.35), vec3<f32>(1.0));
    }
  } else {
    // Triangle / spike / fin border
    if (in.accent.a > 0.01) {
      let rim = smoothstep(-borderWidth - aa, -borderWidth + aa, sd) * fillAlpha;
      rgb = mix(rgb, in.accent.rgb, rim * in.accent.a * 0.85);
    }
  }

  return vec4<f32>(rgb * outAlpha, outAlpha);
}
