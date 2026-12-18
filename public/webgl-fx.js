// Task 7 (Peran 1 - branch `abhidal`):
// Hybrid WebGL2 Post-FX Shader Pass (~90 baris GLSL) dengan fallback aman ke Canvas 2D:
// - Threshold GPU Bloom pada kilau api, es, Bifrost, & parry
// - Dynamic radial point-light di sekitar Kratos
// - Distorsi ruang matriks mat2 di dalam Kubah Prisma E
// - Expanding radial shockwave ring saat Ultimate R Eigen-Break

const VERT_SRC = `#version 300 es
in vec2 a_pos;
out vec2 v_uv;
void main() {
  v_uv = a_pos * 0.5 + 0.5;
  v_uv.y = 1.0 - v_uv.y;
  gl_Position = vec4(a_pos, 0.0, 1.0);
}`;

const FRAG_SRC = `#version 300 es
precision mediump float;
uniform sampler2D u_tex;
uniform vec2 u_res;
uniform vec2 u_player;
uniform vec2 u_prism;
uniform float u_prism_r;
uniform vec2 u_shock;
uniform float u_shock_prog;
uniform float u_time;
in vec2 v_uv;
out vec4 fragColor;

void main() {
  vec2 px = v_uv * u_res;
  vec2 uv = v_uv;

  // 1. mat2 UV swirl/refraction inside Prism E dome
  if (u_prism_r > 1.0) {
    vec2 d = px - u_prism;
    float dist = length(d);
    if (dist < u_prism_r) {
      float falloff = 1.0 - dist / u_prism_r;
      float ang = falloff * 0.45 * sin(u_time * 3.0 + dist * 0.06);
      float c = cos(ang), s = sin(ang);
      mat2 rot = mat2(c, -s, s, c);
      uv = (u_prism + rot * d) / u_res;
    }
  }

  // 2. Expanding radial shockwave ring on Ultimate R
  if (u_shock_prog > 0.01 && u_shock_prog < 0.99) {
    vec2 sd = px - u_shock;
    float sdist = length(sd);
    float ringR = 24.0 + u_shock_prog * 260.0;
    float band = exp(-pow((sdist - ringR) / 18.0, 2.0));
    uv += normalize(sd + vec2(0.001)) * band * 0.016 * (1.0 - u_shock_prog);
  }

  vec4 base = texture(u_tex, clamp(uv, 0.0, 1.0));

  // 3. Threshold Bloom (4-tap cross glow on bright emissive pixels)
  vec2 texel = 2.0 / u_res;
  vec3 bloom = vec3(0.0);
  vec3 s1 = texture(u_tex, clamp(uv + vec2(texel.x, 0.0), 0.0, 1.0)).rgb;
  vec3 s2 = texture(u_tex, clamp(uv - vec2(texel.x, 0.0), 0.0, 1.0)).rgb;
  vec3 s3 = texture(u_tex, clamp(uv + vec2(0.0, texel.y), 0.0, 1.0)).rgb;
  vec3 s4 = texture(u_tex, clamp(uv - vec2(0.0, texel.y), 0.0, 1.0)).rgb;
  vec3 avg = (s1 + s2 + s3 + s4) * 0.25;
  float luma = dot(avg, vec3(0.299, 0.587, 0.114));
  if (luma > 0.56) {
    bloom = avg * (luma - 0.52) * 1.15;
  }

  // 4. Subtle dynamic radial point-light around Kratos
  float pdist = length(px - u_player);
  float plight = exp(-pdist / 220.0) * 0.14;
  vec3 col = base.rgb + bloom + base.rgb * plight;
  fragColor = vec4(col, 1.0);
}`;

function compileShader(gl, type, src) {
  const sh = gl.createShader(type);
  gl.shaderSource(sh, src);
  gl.compileShader(sh);
  if (!gl.getShaderParameter(sh, gl.COMPILE_STATUS)) {
    gl.deleteShader(sh);
    return null;
  }
  return sh;
}

export function createPostFX(sourceCanvas, glCanvas) {
  let gl = null;
  try {
    gl = glCanvas?.getContext('webgl2', { alpha: false, antialias: false }) || null;
  } catch {
    gl = null;
  }

  if (!gl) {
    if (glCanvas) glCanvas.hidden = true;
    if (sourceCanvas) sourceCanvas.hidden = false;
    return { enabled: false, setEnabled() {}, render() {} };
  }

  const vs = compileShader(gl, gl.VERTEX_SHADER, VERT_SRC);
  const fs = compileShader(gl, gl.FRAGMENT_SHADER, FRAG_SRC);
  const prog = vs && fs ? gl.createProgram() : null;
  if (!prog) {
    glCanvas.hidden = true;
    sourceCanvas.hidden = false;
    return { enabled: false, setEnabled() {}, render() {} };
  }
  gl.attachShader(prog, vs);
  gl.attachShader(prog, fs);
  gl.linkProgram(prog);
  gl.useProgram(prog);

  const buf = gl.createBuffer();
  gl.bindBuffer(gl.ARRAY_BUFFER, buf);
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 1, -1, -1, 1, 1, 1]), gl.STATIC_DRAW);
  const loc = gl.getAttribLocation(prog, 'a_pos');
  gl.enableVertexAttribArray(loc);
  gl.vertexAttribPointer(loc, 2, gl.FLOAT, false, 0, 0);

  const tex = gl.createTexture();
  gl.bindTexture(gl.TEXTURE_2D, tex);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);

  const uRes = gl.getUniformLocation(prog, 'u_res');
  const uPlayer = gl.getUniformLocation(prog, 'u_player');
  const uPrism = gl.getUniformLocation(prog, 'u_prism');
  const uPrismR = gl.getUniformLocation(prog, 'u_prism_r');
  const uShock = gl.getUniformLocation(prog, 'u_shock');
  const uShockProg = gl.getUniformLocation(prog, 'u_shock_prog');
  const uTime = gl.getUniformLocation(prog, 'u_time');

  const api = {
    enabled: true,
    setEnabled(on) {
      api.enabled = Boolean(on);
      glCanvas.hidden = !api.enabled;
      sourceCanvas.hidden = api.enabled;
    },
    render(fxUniforms = {}) {
      if (!api.enabled) return;
      const w = sourceCanvas.width;
      const h = sourceCanvas.height;
      if (glCanvas.width !== w || glCanvas.height !== h) {
        glCanvas.width = w;
        glCanvas.height = h;
      }
      gl.viewport(0, 0, w, h);
      gl.bindTexture(gl.TEXTURE_2D, tex);
      gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, sourceCanvas);

      gl.uniform2f(uRes, w, h);
      const pl = fxUniforms.playerScreen || [w * 0.5, h * 0.5];
      gl.uniform2f(uPlayer, pl[0], pl[1]);
      const pc = fxUniforms.prismCenter || [0, 0];
      gl.uniform2f(uPrism, pc[0], pc[1]);
      gl.uniform1f(uPrismR, fxUniforms.prismCenter ? (fxUniforms.prismRadius || 0) : 0);
      const sc = fxUniforms.shockwaveCenter || [0, 0];
      gl.uniform2f(uShock, sc[0], sc[1]);
      gl.uniform1f(uShockProg, fxUniforms.shockwaveCenter ? (fxUniforms.shockwaveProgress || 0) : 0);
      gl.uniform1f(uTime, (performance.now() / 1000) % 1000);
      gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
    },
  };

  api.setEnabled(true);
  return api;
}
