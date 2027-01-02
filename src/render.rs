//! Own low poly drawing: sun shadows, mist, wind, soft background blur.
use crate::mesh::{Mesh, Vtx};
use macroquad::math::*;
use macroquad::miniquad as mq;
use macroquad::window::get_internal_gl;

const CHUNK: usize = 65532;
const SHADOW: u32 = if crate::plat::WEB { 1536 } else { 2048 };
/// depth is kept in the alpha of the picture: a = d / (d + DK)
const DK: f32 = 20.0;

#[derive(Clone, Copy)]
pub struct Env {
    pub sun: Vec3,
    pub sun_col: [f32; 3],
    pub sky_col: [f32; 3],
    pub gnd_col: [f32; 3],
    pub fog_col: [f32; 3],
    /// thickness, how much of it glows near the sun, height where mist lies, how fast it thins upward
    pub fog: [f32; 4],
    pub wind: f32,
    pub lamp: [f32; 3],
}

pub struct Item {
    pub mesh: usize,
    pub model: Mat4,
    pub shadow: bool,
    /// extra soft light from the side of the camera, so a bird never becomes a black shape
    pub fill: f32,
}

pub struct Frame<'a> { /// height of the sea now
    pub tide: f32,
    pub view: Mat4,
    pub proj: Mat4,
    pub cam: Vec3,
    pub items: &'a [Item],
    pub env: Env,
    pub time: f32,
    /// middle and half size of the area that gets shadows
    pub shadow_at: Vec3,
    pub shadow_r: f32,
    /// sharp distance, blur strength in pixels (0 = all sharp)
    pub dof: (f32, f32),
    pub motes: &'a [Vtx],
    /// vignette, colour strength, brightness
    pub grade: [f32; 3],
}

#[repr(C)]
struct U {
    vp: [f32; 16],
    model: [f32; 16],
    light: [f32; 16],
    sun: [f32; 4],
    cam: [f32; 4],
    time: [f32; 4],
    fog: [f32; 4],
    fogc: [f32; 4],
    sunc: [f32; 4],
    skyc: [f32; 4],
    gndc: [f32; 4],
    lamp: [f32; 4],
    look: [f32; 4],
}

#[repr(C)]
struct UP {
    px: [f32; 4],
    grade: [f32; 4],
}

struct GMesh {
    chunks: Vec<(mq::BufferId, i32)>,
}

pub struct Gfx {
    main: mq::Pipeline,
    shadow: mq::Pipeline,
    add: mq::Pipeline,
    post: mq::Pipeline,
    scene_pass: Option<mq::RenderPass>,
    scene_tex: Option<mq::TextureId>,
    size: (u32, u32),
    shadow_pass: mq::RenderPass,
    shadow_tex: mq::TextureId,
    idx: mq::BufferId,
    quad: mq::BufferId,
    motes: mq::BufferId,
    meshes: Vec<GMesh>,
    empty: Vec<usize>,
    /// 3D picture is drawn this many times larger than the window, then made small: smooth edges
    pub scale: f32,
}

const VS: &str = r#"#version 100
attribute vec3 in_pos; attribute vec4 in_nrm; attribute vec4 in_col;
uniform mat4 u_vp; uniform mat4 u_model; uniform mat4 u_light; uniform vec4 u_time;
uniform vec4 u_sun;
varying vec3 v_w; varying vec3 v_n; varying vec4 v_c; varying vec4 v_l;
void main(){
  vec4 w = u_model*vec4(in_pos,1.0);
  // the sea has 10 more: it also goes up and down with the tide
  float sea = step(5.0, in_nrm.w);
  float k = (in_nrm.w - 10.0*sea)*u_time.y;
  float ph = w.x*0.31 + w.z*0.23;
  float t = u_time.x;
  w.x += k*(sin(t*1.3+ph)*0.6 + sin(t*2.9+ph*2.1)*0.25);
  w.z += k*(cos(t*1.1+ph*1.3)*0.5 + sin(t*3.3+ph)*0.2);
  w.y += k*sin(t*1.7+ph)*0.15;
  w.y += sea*u_time.w;
  v_w = w.xyz;
  v_n = (u_model*vec4(in_nrm.xyz,0.0)).xyz;
  v_c = in_col/255.0;
  vec3 nn = length(v_n) > 0.001 ? normalize(v_n) : vec3(0.0);
  if(dot(nn,u_sun.xyz) < 0.0) nn = -nn;
  v_l = u_light*(w + vec4(nn*u_time.z,0.0));
  gl_Position = u_vp*w;
}"#;

const FS: &str = r#"#version 100
precision highp float;
varying vec3 v_w; varying vec3 v_n; varying vec4 v_c; varying vec4 v_l;
uniform sampler2D shadow_map;
uniform vec4 u_sun; uniform vec4 u_cam; uniform vec4 u_fog; uniform vec4 u_fogc;
uniform vec4 u_sunc; uniform vec4 u_skyc; uniform vec4 u_gndc; uniform vec4 u_lamp; uniform vec4 u_look;
float unpack(vec4 c){ return dot(c, vec4(1.0, 1.0/255.0, 1.0/65025.0, 1.0/16581375.0)); }
float lit(vec2 uv, float z){ return step(z, unpack(texture2D(shadow_map, uv)) + 0.0007); }
void main(){
  vec3 n = normalize(v_n);
  vec3 toCam = u_cam.xyz - v_w;
  float d = length(toCam);
  vec3 V = toCam/d;
  if(dot(n,V) < 0.0) n = -n;
  vec3 L = u_sun.xyz;
  vec3 p = v_l.xyz/v_l.w*0.5 + 0.5;
  float sh = 1.0;
  if(p.x>0.0 && p.x<1.0 && p.y>0.0 && p.y<1.0 && p.z<1.0){
    float s = u_sun.w;
    sh = (lit(p.xy,p.z)*2.0 + lit(p.xy+vec2(s,s*0.4),p.z) + lit(p.xy+vec2(-s*0.4,s),p.z)
        + lit(p.xy+vec2(-s,-s*0.4),p.z) + lit(p.xy+vec2(s*0.4,-s),p.z)
        + lit(p.xy+vec2(s*1.6,-s*1.1),p.z) + lit(p.xy+vec2(-s*1.6,s*1.1),p.z)
        + lit(p.xy+vec2(s*1.1,s*1.6),p.z) + lit(p.xy+vec2(-s*1.1,-s*1.6),p.z))/10.0;
  }
  float nl = dot(n,L);
  float dif = clamp(nl*0.85+0.15, 0.0, 1.0);
  vec3 amb = mix(u_gndc.rgb, u_skyc.rgb, n.y*0.5+0.5);
  vec3 base = v_c.rgb;
  vec3 col = base*(amb + u_sunc.rgb*dif*sh);
  // a little light through thin things and a soft edge glow: sweet, not hard
  float rim = pow(1.0-max(dot(n,V),0.0), 3.0);
  col += base*u_sunc.rgb*rim*0.18*(0.4+0.6*sh);
  // the lamp in the hand at night
  float cone = smoothstep(0.86, 0.97, dot(-V, u_look.xyz));
  col += base*u_lamp.rgb*cone*(0.35+0.65*max(dot(n,V),0.0))/(1.0+d*d*0.012);
  col += base*u_cam.w*(0.35+0.65*max(dot(n,V),0.0));
  col = mix(base, col, v_c.a);
  float f = 1.0 - exp(-d*u_fog.x);
  float low = exp(-max(v_w.y-u_fog.z,0.0)*u_fog.w);
  f = clamp(f*(0.45+1.1*low), 0.0, 1.0)*v_c.a;
  float toSun = pow(max(dot(-V,L),0.0), 6.0);
  vec3 fc = u_fogc.rgb + u_sunc.rgb*toSun*u_fog.y;
  col = mix(col, fc, f);
  gl_FragColor = vec4(col, d/(d+20.0));
}"#;

const FS_SHADOW: &str = r#"#version 100
precision highp float;
varying vec3 v_w; varying vec3 v_n; varying vec4 v_c; varying vec4 v_l;
void main(){
  float z = gl_FragCoord.z;
  vec4 e = fract(z*vec4(1.0, 255.0, 65025.0, 16581375.0));
  e -= e.yzww*vec4(1.0/255.0, 1.0/255.0, 1.0/255.0, 0.0);
  gl_FragColor = e;
}"#;

const FS_ADD: &str = r#"#version 100
precision highp float;
varying vec3 v_w; varying vec3 v_n; varying vec4 v_c; varying vec4 v_l;
void main(){ gl_FragColor = vec4(v_c.rgb*v_c.a, 1.0); }"#;

const VS_POST: &str = r#"#version 100
attribute vec2 in_pos; varying vec2 uv;
void main(){ uv = in_pos*0.5+0.5; gl_Position = vec4(in_pos,0.0,1.0); }"#;

const FS_POST: &str = r#"#version 100
precision highp float;
varying vec2 uv; uniform sampler2D tex; uniform vec4 u_px; uniform vec4 u_grade;
float coc(float a){
  float d = u_grade.w*a/max(1.0-a, 0.004);
  return clamp(abs(d-u_px.z)/max(d,0.01)*1.6 - 0.04, 0.0, 1.0);
}
void main(){
  vec4 c0 = texture2D(tex, uv);
  vec3 col = c0.rgb;
  if(u_px.w > 0.5){
    float r0 = coc(c0.a);
    float ro = 6.2832*fract(52.9829*fract(dot(gl_FragCoord.xy, vec2(0.06711056,0.00583715))));
    vec3 sum = c0.rgb; float n = 1.0;
    for(int i=1;i<72;i++){
      float fi = float(i);
      float rr = sqrt(fi/72.0);
      float an = fi*2.39996 + ro;
      vec4 s = texture2D(tex, uv + vec2(cos(an),sin(an))*rr*u_px.xy*u_px.w*r0);
      float rs = coc(s.a);
      // things behind never smear over a sharper thing in front
      if(s.a > c0.a) rs = min(rs, r0);
      float w = clamp(rs/max(r0,0.02)*1.5 - 0.35, 0.0, 1.0);
      sum += s.rgb*w; n += w;
    }
    col = sum/n;
  }
  col *= u_grade.z;
  float g = dot(col, vec3(0.3,0.59,0.11));
  col = mix(vec3(g), col, u_grade.y);
  col = col/(1.0 + max(col-0.88, 0.0)*0.45);
  vec2 q = uv-0.5;
  col *= 1.0 - u_grade.x*dot(q,q)*1.6;
  gl_FragColor = vec4(col, 1.0);
}"#;

/// fewer steps for the blur in a browser: phones are slower
fn post() -> String { if crate::plat::touch() { FS_POST.replace("72", "26") } else if crate::plat::WEB { FS_POST.replace("72", "48") } else { FS_POST.into() } }
fn ctx() -> &'static mut dyn mq::RenderingBackend {
    unsafe { get_internal_gl().quad_context }
}

fn uniforms() -> mq::UniformBlockLayout {
    use mq::{UniformDesc as D, UniformType as T};
    mq::UniformBlockLayout {
        uniforms: vec![
            D::new("u_vp", T::Mat4),
            D::new("u_model", T::Mat4),
            D::new("u_light", T::Mat4),
            D::new("u_sun", T::Float4),
            D::new("u_cam", T::Float4),
            D::new("u_time", T::Float4),
            D::new("u_fog", T::Float4),
            D::new("u_fogc", T::Float4),
            D::new("u_sunc", T::Float4),
            D::new("u_skyc", T::Float4),
            D::new("u_gndc", T::Float4),
            D::new("u_lamp", T::Float4),
            D::new("u_look", T::Float4),
        ],
    }
}

impl Gfx {
    pub fn new() -> Gfx {
        let c = ctx();
        let attrs = [
            mq::VertexAttribute::new("in_pos", mq::VertexFormat::Float3),
            mq::VertexAttribute::new("in_nrm", mq::VertexFormat::Float4),
            mq::VertexAttribute::new("in_col", mq::VertexFormat::Byte4),
        ];
        let layout = [mq::BufferLayout { stride: 32, ..Default::default() }];
        let mk = |c: &mut dyn mq::RenderingBackend, fs: &str, img: &[&str], p: mq::PipelineParams| {
            let sh = c
                .new_shader(
                    mq::ShaderSource::Glsl { vertex: VS, fragment: fs },
                    mq::ShaderMeta { uniforms: uniforms(), images: img.iter().map(|s| s.to_string()).collect() },
                )
                .unwrap_or_else(|e| panic!("shader: {e:?}"));
            c.new_pipeline(&layout, &attrs, sh, p)
        };
        let depth = mq::PipelineParams {
            depth_test: mq::Comparison::LessOrEqual,
            depth_write: true,
            ..Default::default()
        };
        let main = mk(c, FS, &["shadow_map"], depth);
        let shadow = mk(c, FS_SHADOW, &[], depth);
        let add = mk(
            c,
            FS_ADD,
            &[],
            mq::PipelineParams {
                depth_test: mq::Comparison::LessOrEqual,
                depth_write: false,
                color_blend: Some(mq::BlendState::new(mq::Equation::Add, mq::BlendFactor::One, mq::BlendFactor::One)),
                alpha_blend: Some(mq::BlendState::new(mq::Equation::Add, mq::BlendFactor::Zero, mq::BlendFactor::One)),
                ..Default::default()
            },
        );
        let psh = c
            .new_shader(
                mq::ShaderSource::Glsl { vertex: VS_POST, fragment: &post() },
                mq::ShaderMeta {
                    uniforms: mq::UniformBlockLayout {
                        uniforms: vec![
                            mq::UniformDesc::new("u_px", mq::UniformType::Float4),
                            mq::UniformDesc::new("u_grade", mq::UniformType::Float4),
                        ],
                    },
                    images: vec!["tex".to_string()],
                },
            )
            .unwrap_or_else(|e| panic!("post shader: {e:?}"));
        let post = c.new_pipeline(
            &[mq::BufferLayout::default()],
            &[mq::VertexAttribute::new("in_pos", mq::VertexFormat::Float2)],
            psh,
            mq::PipelineParams::default(),
        );
        let shadow_tex = c.new_render_texture(mq::TextureParams {
            width: SHADOW,
            height: SHADOW,
            format: mq::TextureFormat::RGBA8,
            min_filter: mq::FilterMode::Nearest,
            mag_filter: mq::FilterMode::Nearest,
            ..Default::default()
        });
        let sdepth = c.new_render_texture(mq::TextureParams {
            width: SHADOW,
            height: SHADOW,
            format: mq::TextureFormat::Depth,
            ..Default::default()
        });
        let shadow_pass = c.new_render_pass(shadow_tex, Some(sdepth));
        let ind: Vec<u16> = (0..CHUNK as u16).collect();
        let idx = c.new_buffer(mq::BufferType::IndexBuffer, mq::BufferUsage::Immutable, mq::BufferSource::slice(&ind));
        let q: [f32; 12] = [-1., -1., 1., -1., 1., 1., -1., -1., 1., 1., -1., 1.];
        let quad = c.new_buffer(mq::BufferType::VertexBuffer, mq::BufferUsage::Immutable, mq::BufferSource::slice(&q));
        let motes = c.new_buffer(
            mq::BufferType::VertexBuffer,
            mq::BufferUsage::Stream,
            mq::BufferSource::empty::<Vtx>(CHUNK),
        );
        Gfx {
            main, shadow, add, post,
            scene_pass: None, scene_tex: None, size: (0, 0),
            shadow_pass, shadow_tex, idx, quad, motes,
            meshes: Vec::new(),
            empty: Vec::new(),
            scale: 2.0,
        }
    }

    fn upload_new(&mut self, m: &Mesh) -> Vec<(mq::BufferId, i32)> {
        let c = ctx();
        m.v.chunks(CHUNK)
            .map(|ch| (c.new_buffer(mq::BufferType::VertexBuffer, mq::BufferUsage::Immutable, mq::BufferSource::slice(ch)), ch.len() as i32))
            .collect()
    }
    pub fn free(&mut self, id: usize) {
        let c = ctx();
        for (b, _) in self.meshes[id].chunks.drain(..) { c.delete_buffer(b); }
        self.empty.push(id);
    }
    pub fn replace(&mut self, id: usize, m: &Mesh) {
        let n = self.upload_new(m);
        let c = ctx();
        for (b, _) in std::mem::replace(&mut self.meshes[id].chunks, n) { c.delete_buffer(b); }
    }
    pub fn upload(&mut self, m: &Mesh) -> usize {
        let n = self.upload_new(m);
        if let Some(i) = self.empty.pop() { self.meshes[i].chunks = n; return i; }
        self.meshes.push(GMesh { chunks: n });
        self.meshes.len() - 1
    }

    fn target(&mut self, w: u32, h: u32) {
        if self.size == (w, h) {
            return;
        }
        let c = ctx();
        if let Some(p) = self.scene_pass.take() {
            c.delete_render_pass(p);
            if let Some(t) = self.scene_tex.take() { c.delete_texture(t); }
        }
        let tex = c.new_render_texture(mq::TextureParams { width: w, height: h, ..Default::default() });
        let dep = c.new_render_texture(mq::TextureParams {
            width: w,
            height: h,
            format: mq::TextureFormat::Depth,
            ..Default::default()
        });
        self.scene_pass = Some(c.new_render_pass(tex, Some(dep)));
        self.scene_tex = Some(tex);
        self.size = (w, h);
    }

    pub fn render(&mut self, f: &Frame) {
        unsafe { get_internal_gl().flush() };
        let (sw, sh) = (macroquad::window::screen_width(), macroquad::window::screen_height());
        let (w, h) = ((sw * self.scale) as u32, (sh * self.scale) as u32);
        self.target(w, h);
        let c = ctx();

        let up = if f.env.sun.y.abs() > 0.95 { Vec3::X } else { Vec3::Y };
        let lv = Mat4::look_at_rh(f.shadow_at + f.env.sun * (f.shadow_r * 2.0 + 10.0), f.shadow_at, up);
        let r = f.shadow_r;
        let light = Mat4::orthographic_rh_gl(-r, r, -r, r, 0.1, r * 4.0 + 20.0) * lv;
        let vp = f.proj * f.view;
        let v4 = |a: [f32; 3], w: f32| [a[0], a[1], a[2], w];
        let mut u = U {
            vp: light.to_cols_array(),
            model: Mat4::IDENTITY.to_cols_array(),
            light: light.to_cols_array(),
            sun: v4(f.env.sun.to_array(), 1.3 / SHADOW as f32),
            cam: v4(f.cam.to_array(), 0.0),
            time: [f.time, f.env.wind, f.shadow_r * 0.0022, f.tide],
            fog: f.env.fog,
            fogc: v4(f.env.fog_col, 0.0),
            sunc: v4(f.env.sun_col, 0.0),
            skyc: v4(f.env.sky_col, 0.0),
            gndc: v4(f.env.gnd_col, 0.0),
            lamp: v4(f.env.lamp, 0.0),
            look: [-f.view.row(2).x, -f.view.row(2).y, -f.view.row(2).z, 0.0],
        };

        // 1. what the sun sees
        c.begin_pass(Some(self.shadow_pass), mq::PassAction::clear_color(1.0, 1.0, 1.0, 1.0));
        c.apply_pipeline(&self.shadow);
        for it in f.items.iter().filter(|i| i.shadow) {
            u.model = it.model.to_cols_array();
            for (vb, n) in &self.meshes[it.mesh].chunks {
                c.apply_bindings(&mq::Bindings { vertex_buffers: vec![*vb], index_buffer: self.idx, images: vec![] });
                c.apply_uniforms(mq::UniformsSource::table(&u));
                c.draw(0, *n, 1);
            }
        }
        c.end_render_pass();

        // 2. the world
        u.vp = vp.to_cols_array();
        let fc = f.env.fog_col;
        c.begin_pass(
            self.scene_pass,
            mq::PassAction::Clear { color: Some((fc[0], fc[1], fc[2], 0.98)), depth: Some(1.0), stencil: None },
        );
        c.apply_pipeline(&self.main);
        for it in f.items {
            u.model = it.model.to_cols_array();
            u.cam[3] = it.fill;
            for (vb, n) in &self.meshes[it.mesh].chunks {
                c.apply_bindings(&mq::Bindings {
                    vertex_buffers: vec![*vb],
                    index_buffer: self.idx,
                    images: vec![self.shadow_tex],
                });
                c.apply_uniforms(mq::UniformsSource::table(&u));
                c.draw(0, *n, 1);
            }
        }
        if !f.motes.is_empty() {
            let n = f.motes.len().min(CHUNK);
            c.buffer_update(self.motes, mq::BufferSource::slice(&f.motes[..n]));
            c.apply_pipeline(&self.add);
            u.model = Mat4::IDENTITY.to_cols_array();
            u.time[1] = 0.0;
            c.apply_bindings(&mq::Bindings { vertex_buffers: vec![self.motes], index_buffer: self.idx, images: vec![] });
            c.apply_uniforms(mq::UniformsSource::table(&u));
            c.draw(0, n as i32, 1);
        }
        c.end_render_pass();

        // 3. to the window: blur far things, colour, soft dark corners
        c.begin_default_pass(mq::PassAction::Nothing);
        c.apply_pipeline(&self.post);
        c.apply_bindings(&mq::Bindings {
            vertex_buffers: vec![self.quad],
            index_buffer: self.idx,
            images: vec![self.scene_tex.unwrap()],
        });
        let up = UP {
            px: [1.0 / w as f32, 1.0 / h as f32, f.dof.0, f.dof.1 * self.scale],
            grade: [f.grade[0], f.grade[1], f.grade[2], DK],
        };
        c.apply_uniforms(mq::UniformsSource::table(&up));
        c.draw(0, 6, 1);
        c.end_render_pass();
    }
}
