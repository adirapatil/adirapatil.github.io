struct Particle {
  posVel: vec4<f32>,   // x, y, vx, vy
  lifeSize: vec4<f32>, // life, maxLife, size, _pad
  color: vec4<f32>,    // r, g, b, a
};

struct ParticleUniforms {
  u0: vec4<f32>, // camX, camY, camZoom, viewportW
  u1: vec4<f32>, // viewportH, time, reducedMotion, dt
  u2: vec4<f32>, // damping, countF, _p0, _p1
};

@group(0) @binding(0) var<uniform> uni: ParticleUniforms;
@group(0) @binding(1) var<storage, read_write> particles: array<Particle>;

@compute @workgroup_size(64)
fn cs_main(@builtin(global_invocation_id) gid: vec3<u32>) {
  let idx = gid.x;
  let maxCount = u32(uni.u2.y);
  if (idx >= maxCount) {
    return;
  }

  var p = particles[idx];
  let life = p.lifeSize.x;
  if (life <= 0.0) {
    return;
  }

  let dt = clamp(uni.u1.w, 0.0, 0.05);
  let nextLife = life - dt;
  if (nextLife <= 0.0) {
    p.lifeSize.x = 0.0;
    particles[idx] = p;
    return;
  }

  let damping = exp(-uni.u2.x * dt);
  let vel = p.posVel.zw * damping;
  let pos = p.posVel.xy + vel * dt;

  p.posVel = vec4<f32>(pos.x, pos.y, vel.x, vel.y);
  p.lifeSize.x = nextLife;
  particles[idx] = p;
}

struct VsIn {
  @builtin(vertex_index) vid: u32,
  @location(0) posVel: vec4<f32>,
  @location(1) lifeSize: vec4<f32>,
  @location(2) color: vec4<f32>,
};

struct VsOut {
  @builtin(position) clipPos: vec4<f32>,
  @location(0) uv: vec2<f32>,
  @location(1) color: vec4<f32>,
};

@vertex
fn vs_main(in: VsIn) -> VsOut {
  var out: VsOut;
  let life = in.lifeSize.x;
  let maxLife = in.lifeSize.y;
  if (life <= 0.0001 || maxLife <= 0.0001 || in.color.a <= 0.001) {
    out.clipPos = vec4<f32>(2.0, 2.0, 0.0, 1.0);
    out.uv = vec2<f32>(0.0);
    out.color = vec4<f32>(0.0);
    return out;
  }

  let quadIdx = in.vid % 6u;
  var corner = vec2<f32>(-1.0, -1.0);
  if (quadIdx == 1u) {
    corner = vec2<f32>(1.0, -1.0);
  } else if (quadIdx == 2u || quadIdx == 4u) {
    corner = vec2<f32>(1.0, 1.0);
  } else if (quadIdx == 5u) {
    corner = vec2<f32>(-1.0, 1.0);
  }

  let life01 = clamp(life / maxLife, 0.0, 1.0);
  let radius = max(in.lifeSize.z, 1.0) * (0.35 + 0.65 * life01);
  let worldPos = in.posVel.xy + corner * radius * 1.65;

  let cam = vec2<f32>(uni.u0.x, uni.u0.y);
  let camZoom = max(uni.u0.z, 0.0001);
  let viewport = vec2<f32>(max(uni.u0.w, 1.0), max(uni.u1.x, 1.0));

  let ndcX = ((worldPos.x - cam.x) * camZoom) / (viewport.x * 0.5);
  let ndcY = -((worldPos.y - cam.y) * camZoom) / (viewport.y * 0.5);

  out.clipPos = vec4<f32>(ndcX, ndcY, 0.0, 1.0);
  out.uv = corner * 1.65;
  out.color = vec4<f32>(in.color.rgb, in.color.a * life01);
  return out;
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
  let r2 = dot(in.uv, in.uv);
  if (r2 > 2.72) {
    discard;
  }
  let core = exp(-r2 * 4.2);
  let halo = exp(-r2 * 1.35) * 0.45;
  let alpha = clamp((core + halo) * in.color.a, 0.0, 1.0);
  return vec4<f32>(in.color.rgb * alpha, alpha);
}
