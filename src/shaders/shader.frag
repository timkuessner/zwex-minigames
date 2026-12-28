#version 100

precision mediump float;

varying lowp vec2 uv;
varying lowp vec4 color;

uniform sampler2D Texture;

vec2 CRTCurveUV(vec2 uv) {
    uv = uv * 2.0 - 1.0;

    vec2 offset = abs(uv.yx) / vec2(6.0, 4.0);

    uv += uv * offset * offset;

    return uv * 0.5 + 0.5;
}

float vignette(vec2 uv) {
    float value = uv.x * uv.y * (1.0 - uv.x) * (1.0 - uv.y);

    return clamp(pow(16.0 * value, 0.3), 0.0, 1.0);
}

vec3 CRTEffects(vec3 color, vec2 uv) {
    float scanline = clamp(
        0.95 + 0.05 * cos(3.14159 * uv.y * 240.0),
        0.0,
        1.0
    );

    float grille = 0.85 + 0.15 * clamp(
        1.5 * cos(3.14159 * uv.x * 640.0),
        0.0,
        1.0
    );

    return color * scanline * grille * 1.2;
}

void main() {
    float margin = 0.03;

    vec2 screenUV = (uv - 0.5) / (1.0 - 2.0 * margin) + 0.5;

    vec2 crtUV = CRTCurveUV(screenUV);

    if (
        crtUV.x < 0.0 || crtUV.x > 1.0 ||
        crtUV.y < 0.0 || crtUV.y > 1.0
    ) {
        gl_FragColor = vec4(0.0, 0.0, 0.0, 1.0);
        return;
    }

    vec4 pixel = texture2D(Texture, crtUV) * color;

    vec3 result = pixel.rgb;

    result *= vignette(crtUV);
    result = CRTEffects(result, crtUV);

    gl_FragColor = vec4(result, pixel.a);
}