// Flou du fond derrière une modale : un triangle plein écran par passe.
// `fs_downsample` réduit la scène au quart en pesant chacun de ses pixels ;
// `fs_blur` fait un flou gaussien à 9 échantillons dans `direction`
// (horizontal puis vertical, sur la texture réduite) ; `fs_composite`
// agrandit le résultat et pose le voile sombre.

struct Params {
    // Taille d'un texel de la texture lue, en coordonnées uv.
    texel: vec2<f32>,
    // (1, 0) pour la passe horizontale, (0, 1) pour la verticale.
    direction: vec2<f32>,
    // Part de noir mélangée à la composition, 0 = aucune.
    veil: f32,
    _pad: f32,
    _pad2: vec2<f32>,
};

@group(0) @binding(0) var src_tex: texture_2d<f32>;
@group(0) @binding(1) var src_samp: sampler;
@group(1) @binding(0) var<uniform> params: Params;

struct VsOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

// Trois sommets couvrant tout l'écran : (-1,-1), (3,-1), (-1,3).
@vertex
fn vs_main(@builtin(vertex_index) vi: u32) -> VsOut {
    let x = f32((vi << 1u) & 2u);
    let y = f32(vi & 2u);
    var out: VsOut;
    out.clip = vec4<f32>(x * 2.0 - 1.0, y * 2.0 - 1.0, 0.0, 1.0);
    out.uv = vec2<f32>(x, 1.0 - y);
    return out;
}

// Poids gaussiens (sigma ≈ 2 texels), normalisés sur 9 échantillons.
const W0: f32 = 0.2042;
const W1: f32 = 0.1802;
const W2: f32 = 0.1238;
const W3: f32 = 0.0663;
const W4: f32 = 0.0276;

fn tap(uv: vec2<f32>, step: vec2<f32>, k: f32) -> vec4<f32> {
    return textureSample(src_tex, src_samp, uv + step * k)
        + textureSample(src_tex, src_samp, uv - step * k);
}

// Quatre lectures bilinéaires à ±1 pixel de scène du centre du bloc 4×4 :
// chacune moyenne 2×2 pixels, les seize pixels du bloc comptent pareil.
@fragment
fn fs_downsample(in: VsOut) -> @location(0) vec4<f32> {
    let d = params.texel;
    return (textureSample(src_tex, src_samp, in.uv + vec2<f32>(-d.x, -d.y))
        + textureSample(src_tex, src_samp, in.uv + vec2<f32>(d.x, -d.y))
        + textureSample(src_tex, src_samp, in.uv + vec2<f32>(-d.x, d.y))
        + textureSample(src_tex, src_samp, in.uv + vec2<f32>(d.x, d.y))) * 0.25;
}

@fragment
fn fs_blur(in: VsOut) -> @location(0) vec4<f32> {
    let step = params.direction * params.texel;
    var acc = textureSample(src_tex, src_samp, in.uv) * W0;
    acc += tap(in.uv, step, 1.0) * W1;
    acc += tap(in.uv, step, 2.0) * W2;
    acc += tap(in.uv, step, 3.0) * W3;
    acc += tap(in.uv, step, 4.0) * W4;
    return acc;
}

@fragment
fn fs_composite(in: VsOut) -> @location(0) vec4<f32> {
    let c = textureSample(src_tex, src_samp, in.uv);
    return vec4<f32>(c.rgb * (1.0 - params.veil), c.a + params.veil * (1.0 - c.a));
}
