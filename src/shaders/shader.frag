#version 100

precision lowp float;

varying vec2 uv;
varying vec4 color;

uniform sampler2D Texture;

void main() {
    vec4 pixel = texture2D(Texture, uv) * color;

    float scanline = sin(uv.y * 240.0 * 3.14159);
    float brightness = 0.85 + 0.13 * scanline;

    gl_FragColor = vec4(pixel.rgb * brightness, pixel.a);
}