precision highp float;
attribute vec3 position, normal;
uniform vec4 placement;
uniform vec3 angles;
uniform vec2 tilt, extent;
uniform bool depthPass, catcher;
varying vec3 localPoint, worldNormal, shadowCoord;

vec3 rotateXYZ(vec3 p, vec3 a) {
    vec3 c = cos(a), s = sin(a);
    p.xy = mat2(c.z, s.z, -s.z, c.z) * p.xy;
    p.xz = mat2(c.y, -s.y, s.y, c.y) * p.xz;
    p.yz = mat2(c.x, s.x, -s.x, c.x) * p.yz;
    return p;
}

vec3 lightSpace(vec3 p) {
    vec3 eye = vec3(-3., 5., 8.);
    vec3 z = normalize(eye);
    vec3 x = normalize(cross(vec3(0., 1., 0.), z));
    vec3 y = cross(z, x);
    return vec3(dot(p, x) / 10. + .5, dot(p, y) / 10. + .5,
                (dot(eye - p, z) - .5) / 499.5);
}

void main() {
    localPoint = position;
    vec3 group = vec3(tilt, 0.);
    vec3 world = rotateXYZ(placement.xyz + rotateXYZ(position * placement.w, angles), group);
    worldNormal = rotateXYZ(rotateXYZ(normal, angles), group);
    if (catcher) {
        world = position;
        worldNormal = vec3(0., 0., 1.);
    }
    shadowCoord = lightSpace(world + .03 * worldNormal);
    if (depthPass) {
        gl_Position = vec4(lightSpace(world) * 2. - 1., 1.);
    } else {
        gl_Position = vec4(world.xy / extent, 2. * (12. - world.z - .1) / 49.9 - 1., 1.);
    }
}
