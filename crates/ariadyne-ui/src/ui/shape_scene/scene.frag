precision highp float;
uniform highp sampler2D shadowMap;
uniform bool depthPass, catcher;
uniform vec3 color;
uniform float clockTime;
uniform int finish;
varying vec3 localPoint, worldNormal, shadowCoord;

float visibility() {
    float sum = 0.;
    for (int y = -1; y <= 1; ++y) {
        for (int x = -1; x <= 1; ++x) {
            vec2 uv = shadowCoord.xy + vec2(float(x), float(y)) * (4. / 1024.);
            sum += step(shadowCoord.z - .0005, texture2D(shadowMap, uv).r);
        }
    }
    return sum / 9.;
}

float hashPoint(vec3 p) {
    return fract(sin(dot(p, vec3(12.9898, 78.233, 37.719))) * 43758.5453);
}

float pattern(vec3 p) {
    if (finish == 0) {
        return 1. - smoothstep(.87, .98, hashPoint(floor(p * 125.))) * .22;
    }
    if (finish == 1) {
        float wash = .5 + .5 * sin(p.y * 5. + sin(p.x * 3.));
        return .90 + wash * .10;
    }
    if (finish == 2) {
        float contour = sin(p.x * 21. + sin(p.y * 9. + clockTime * .35) * 2.4 + p.z * 7.);
        return .80 + smoothstep(.45, .92, contour) * .20;
    }
    return .94 + hashPoint(floor(p * 180.)) * .06;
}

vec3 linearRGB(vec3 c) {
    return mix(c / 12.92, pow((c + .055) / 1.055, vec3(2.4)), step(.04045, c));
}

vec3 displayRGB(vec3 c) {
    mat3 inputMatrix = mat3(.59719,.07600,.02840, .35458,.90834,.13383, .04823,.01566,.83777);
    mat3 outputMatrix = mat3(1.60475,-.10208,-.00327, -.53108,1.10813,-.07276, -.07367,-.00605,1.07602);
    vec3 v = inputMatrix * (c * (1.05 / .6));
    vec3 a = v * (v + .0245786) - .000090537;
    vec3 b = v * (.983729 * v + .432951) + .238081;
    v = clamp(outputMatrix * (a / b), 0., 1.);
    return mix(12.92 * v, 1.055 * pow(v, vec3(1. / 2.4)) - .055, step(.0031308, v));
}

const float invPi = .31830988618;

float ggx(float rough, float nl, float nv, float nh, float vh) {
    float a2 = rough * rough * rough * rough;
    float d = nh * nh * (a2 - 1.) + 1.;
    float v = nl * sqrt(nv * nv * (1. - a2) + a2) + nv * sqrt(nl * nl * (1. - a2) + a2);
    float fresnel = .04 + .96 * exp2((-5.55473 * vh - 6.98316) * vh);
    return fresnel * invPi * a2 / (d * d) * .5 / max(v, .000001);
}

vec3 directLight(vec3 n, vec3 l, vec3 diffuse, float rough, float coat) {
    vec3 h = normalize(l + vec3(0., 0., 1.));
    float nl = max(dot(n, l), 0.), nv = max(n.z, 0.), nh = max(dot(n, h), 0.);
    float fc = .04 + .96 * pow(1. - min(nv, 1.), 5.);
    return nl * ((diffuse + ggx(rough, nl, nv, nh, h.z)) * (1. - coat * fc)
                 + coat * ggx(.3, nl, nv, nh, h.z));
}

void main() {
    if (depthPass) {
        gl_FragColor = vec4(1.);
        return;
    }
    float lit = visibility();
    if (catcher) {
        gl_FragColor = vec4(displayRGB(linearRGB(vec3(75., 58., 67.) / 255.)), 1.) * (.12 * (1. - lit));
        return;
    }
    vec3 n = normalize(worldNormal);
    vec3 diffuse = linearRGB(color) * pattern(localPoint) * invPi;
    float rough = finish == 1 ? .22 : (finish == 0 ? .82 : .55);
    float coat = finish == 1 ? .85 : .08;
    vec3 sky = mix(linearRGB(vec3(159., 138., 122.) / 255.), vec3(1.), .5 + .5 * n.y);
    vec3 result = 1.8 * sky * diffuse * (1. - coat * (.04 + .96 * pow(1. - clamp(n.z, 0., 1.), 5.)));
    result += 3. * lit * linearRGB(vec3(255., 246., 232.) / 255.)
              * directLight(n, normalize(vec3(-3., 5., 8.)), diffuse, rough, coat);
    result += linearRGB(vec3(201., 218., 255.) / 255.)
              * directLight(n, normalize(vec3(4., -2., 5.)), diffuse, rough, coat);
    gl_FragColor = vec4(displayRGB(result), 1.);
}
