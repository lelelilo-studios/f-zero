//! Written by `shaderc pack` from shaders/frame.glsl. Do not edit.
#![allow(non_snake_case)]
/// what every surface shares; laid out as the shaders see it
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct U {
    pub projectionMatrix: [f32; 16],
    pub viewMatrix: [f32; 16],
    pub cameraPosition: [f32; 3],
    pub uTime: f32,
    pub uSunDir: [f32; 3],
    _p0: [f32; 1],
    pub uSunE: [f32; 3],
    _p1: [f32; 1],
    pub uSH: [[f32; 4]; 9],
    pub uEnc: [f32; 2],
    _p2: [f32; 2],
    pub uFog: [f32; 4],
    pub uCam: [f32; 3],
    _p3: [f32; 1],
    pub uSunW: [f32; 3],
    _p4: [f32; 1],
    pub uLampC: [f32; 3],
    _p5: [f32; 1],
    pub uLamp: [f32; 4],
    pub uOrb: [f32; 4],
    pub uVy: [f32; 3],
    _p6: [f32; 1],
    pub uHaze: [f32; 3],
    pub uDive: f32,
    pub uSunK: f32,
    pub uSink: f32,
    pub uFroth: f32,
    pub uPit: f32,
    pub uCav: [f32; 4],
    pub uRefl: f32,
    pub uClipY: f32,
    pub uShadowOn: f32,
    pub uMaxL: f32,
    pub uRH: f32,
    _p7: [f32; 3],
    pub uAmb: [[f32; 4]; 4],
    pub uAmbF: [f32; 12],
    pub uDust: [f32; 4],
    pub uClD: [f32; 4],
    pub uClR: [f32; 3],
    _p8: [f32; 1],
    pub uClE: [f32; 2],
    pub uClF: f32,
    _p9: [f32; 1],
    pub uShadowMS: [f32; 16],
    pub uShadowM0: [f32; 16],
    pub uShadowM1: [f32; 16],
    pub uShadowTS: [f32; 4],
    pub uShadowT0: [f32; 4],
    pub uShadowT1: [f32; 4],
}
impl Default for U {
    fn default() -> Self {
        Self { projectionMatrix: [0.; 16], viewMatrix: [0.; 16], cameraPosition: [0.; 3], uTime: 0., uSunDir: [0.; 3], _p0: [0.; 1], uSunE: [0.; 3], _p1: [0.; 1], uSH: [[0.; 4]; 9], uEnc: [0.; 2], _p2: [0.; 2], uFog: [0.; 4], uCam: [0.; 3], _p3: [0.; 1], uSunW: [0.; 3], _p4: [0.; 1], uLampC: [0.; 3], _p5: [0.; 1], uLamp: [0.; 4], uOrb: [0.; 4], uVy: [0.; 3], _p6: [0.; 1], uHaze: [0.; 3], uDive: 0., uSunK: 0., uSink: 0., uFroth: 0., uPit: 0., uCav: [0.; 4], uRefl: 0., uClipY: 0., uShadowOn: 0., uMaxL: 0., uRH: 0., _p7: [0.; 3], uAmb: [[0.; 4]; 4], uAmbF: [0.; 12], uDust: [0.; 4], uClD: [0.; 4], uClR: [0.; 3], _p8: [0.; 1], uClE: [0.; 2], uClF: 0., _p9: [0.; 1], uShadowMS: [0.; 16], uShadowM0: [0.; 16], uShadowM1: [0.; 16], uShadowTS: [0.; 4], uShadowT0: [0.; 4], uShadowT1: [0.; 4], }
    }
}
const _: () = assert!(std::mem::size_of::<U>() == 944);
