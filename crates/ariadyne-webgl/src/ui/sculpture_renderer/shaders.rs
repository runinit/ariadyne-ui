//! Linear lighting, ACES filmic display transform and procedural material shaders.

pub(super) const COLOR: &str = r"
precision highp float;
vec3 srgb(vec3 c) {
    c = max(c, vec3(0.));
    return mix(12.92*c, 1.055*pow(c,vec3(1./2.4))-.055, step(.0031308,c));
}
vec3 display(vec3 c) {
    mat3 inputMatrix = mat3(.59719,.076,.0284, .35458,.90834,.13383, .04823,.01566,.83777);
    mat3 outputMatrix = mat3(1.60475,-.10208,-.00327, -.53108,1.10813,-.07276, -.07367,-.00605,1.07602);
    vec3 v = inputMatrix * (c * (1.05/.6));
    vec3 fit = (v*(v+.0245786)-.000090537)/(v*(.983729*v+.432951)+.238081);
    return srgb(clamp(outputMatrix*fit,0.,1.));
}
";

pub(super) const QUAD: &str = r"
attribute vec2 position;
uniform vec2 uvScale;
varying vec2 vUv;
void main() {
    vUv = .5 + position * uvScale;
    gl_Position = vec4(position,0.,1.);
}
";

pub(super) const MESH: &str = r"
attribute vec3 position, normal;
uniform mat4 projection, model;
varying vec3 N;
void main() {
    N = mat3(model)*normal;
    gl_Position = projection*model*vec4(position,1.);
}
";

pub(super) const POINT: &str = r"
attribute vec3 position, color;
uniform mat4 projection, model;
uniform float size;
varying vec3 tint;
void main() {
    tint = color;
    gl_Position = projection*model*vec4(position,1.);
    gl_PointSize = size;
}
";

pub(super) const DISC: &str = r"
varying vec3 tint;
void main() {
    float alpha = clamp((.48-length(gl_PointCoord-.5))*25.,0.,1.);
    if (alpha < .2) discard;
    gl_FragColor = vec4(srgb(tint),alpha);
}
";

pub(super) const STUDIO: &str = r"
varying vec2 vUv;uniform vec3 paper;uniform vec3 a;uniform vec3 b;uniform vec3 ink;uniform float studio;
 void main(){vec2 p=(vUv-.5)*5.;float f;
 if(studio<.5){f=smoothstep(.20,.32,sin(p.x*4.+sin(p.y*3.)*1.4));}
 else if(studio<1.5){vec2 q=fract(p*1.4)-.5;float r=length(q),ang=atan(q.y,q.x);f=1.-smoothstep(.26,.31,r*(1.+.16*cos(5.*ang)));}
 else{vec2 q=fract(p*1.25)-.5;f=1.-smoothstep(.16,.19,min(abs(q.x+q.y),abs(q.x-q.y)));}
 vec3 pigment=mix(mix(a,b,smoothstep(-2.,2.,p.y)),ink,.2);vec3 c=mix(paper,pigment,f*.9);gl_FragColor=vec4(c,1.);
 gl_FragColor.rgb=display(gl_FragColor.rgb);
 }
";

pub(super) const POST: &str = r"
varying vec2 vUv;uniform sampler2D picture;uniform sampler2D field;uniform float strength;uniform float chromatic;
 void main(){vec3 current=texture2D(field,vUv).rgb;vec2 v=(current.xy*255.-128.)/127.;vec2 delta=v*strength;vec2 uv=clamp(vUv-delta,vec2(.001),vec2(.999));vec2 fringe=delta*chromatic*.22;
 vec3 c=vec3(texture2D(picture,clamp(uv+fringe,vec2(.001),vec2(.999))).r,texture2D(picture,uv).g,texture2D(picture,clamp(uv-fringe,vec2(.001),vec2(.999))).b);gl_FragColor=vec4(c,1.);
 gl_FragColor.rgb=display(gl_FragColor.rgb);
 }
";

pub(super) const SURFACE: &str = r"
varying vec3 N;
uniform vec3 accent;
uniform vec2 texel;
uniform sampler2D picture;
uniform float ior, frost, thickness, dispersion;
const vec3 V = vec3(0.,0.,1.);
const float PI = 3.14159265;
vec3 environment(vec3 r) {
    vec3 ar = abs(r);
    vec2 uv = ar.x > max(ar.y,ar.z) ? r.zy/ar.x : (ar.y>ar.z ? r.xz/ar.y : r.xy/ar.z);
    uv = uv*.5+.5;
    vec2 d = uv-vec2(r.x+r.z<0.?.7:.3,.3);
    float patchLight = exp(-dot(d*d,vec2(1./.013,1./.16)));
    return pow(min(vec3(1.),.75-.5*uv.y+patchLight*vec3(.70,.72,.76)),vec3(2.2));
}
vec3 fresnel(vec3 base,float cosine) {
    return base+(1.-base)*pow(1.-clamp(cosine,0.,1.),5.);
}
float ggx(float nh,float nl,float nv,float roughness) {
    float a2 = pow(max(.06,roughness),4.);
    float f = nh*nh*(a2-1.)+1.;
    float vis = .5/max(.0001,nl*sqrt(nv*nv*(1.-a2)+a2)+nv*sqrt(nl*nl*(1.-a2)+a2));
    return a2*vis/max(.0000001,PI*f*f);
}
vec3 light(vec3 n,vec3 l,vec3 energy,vec3 diffuse,vec3 f0,float rough,float coat) {
    vec3 h = normalize(l+V);
    float nl = max(0.,dot(n,l)), nv = max(0.,n.z), nh = max(0.,dot(n,h));
    vec3 spec = fresnel(f0,h.z)*ggx(nh,nl,nv,rough);
    spec += coat*fresnel(vec3(.04),h.z)*ggx(nh,nl,nv,.1);
    return energy*nl*(diffuse/PI+spec);
}
vec3 blur(vec2 uv) {
    vec2 d = frost*vec2(.024,0.);
    return .4*texture2D(picture,uv).rgb+.15*(texture2D(picture,uv+d).rgb+
        texture2D(picture,uv-d).rgb+texture2D(picture,uv+d.yx).rgb+texture2D(picture,uv-d.yx).rgb);
}
void main() {
    vec3 n=normalize(N);
    float nv=clamp(n.z,0.,1.);
    bool glass = ior>=1.;
    float rough=glass?frost:.26, coat=glass?.25:.8;
    vec3 diffuse=glass?vec3(0.):accent*.96;
    vec3 f0=glass?vec3(pow((ior-1.)/(ior+1.),2.)):mix(vec3(.04),accent,.04);
    f0 *= 1.+(glass?.05:.22)*cos(vec3(0.,2.,4.)+nv*12.);
    vec3 hemi=.85*mix(vec3(.328,.262,.235),vec3(1.),n.y*.5+.5);
    vec3 c=hemi*diffuse/PI;
    c+=light(n,normalize(vec3(-3.,4.,5.)),1.8*vec3(1.,.956,.871),diffuse,f0,rough,coat);
    c+=light(n,normalize(vec3(4.,-1.,3.)),.65*vec3(.745,.823,1.),diffuse,f0,rough,coat);
    vec3 F=fresnel(f0,nv);
    c+=(glass?.65:1.)*environment(reflect(-V,n))*(F+coat*fresnel(vec3(.04),nv));
    if (glass) {
        vec2 uv=gl_FragCoord.xy*texel;
        vec2 bend=refract(-V,n,1./ior).xy*(ior-1.)*thickness*.32;
        vec2 fringe=bend*dispersion*.08;
        vec3 transmitted=vec3(blur(uv+bend+fringe).r,blur(uv+bend).g,blur(uv+bend-fringe).b);
        vec3 attenuation=exp(log(max(accent,vec3(.001)))*thickness/6.);
        c+=pow(transmitted,vec3(2.2))*attenuation*mix(accent,vec3(1.),.9)*(1.-F);
    }
    // Flow stores linear light until the final post pass.
    gl_FragColor=vec4(glass?display(c):c,1.);
}
";
