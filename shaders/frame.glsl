// What every surface shares. One block, bound once per view; the Rust side writes it by these names.
uniform mat4 projectionMatrix, viewMatrix;
uniform vec3 cameraPosition;
uniform float uTime;
uniform vec3 uSunDir, uSunE, uSH[9];
uniform vec2 uEnc;                                   // how the sky's light is packed into eight bits
uniform vec4 uFog;                                   // density, height falloff, strength
uniform vec3 uCam, uSunW, uLampC;                    // the eye; the sun once refracted into the sea; colour of the one point light
uniform vec4 uLamp;                                  // for the instant something is hit or goes up: where, how strong
uniform vec4 uOrb;                                   // how high the eye is: km, share of the air below it, share of the ground that is the planet's, whether heights run ahead of the road's
uniform vec3 uVy, uHaze;
uniform float uDive, uSunK, uSink, uFroth, uPit;
uniform vec4 uCav;
uniform float uRefl, uClipY, uShadowOn, uMaxL, uRH;
uniform vec3 uAmb[4];                                // Redwake: light that reaches a craft by way of the rock round it
uniform mat3 uAmbF;
uniform vec4 uDust;
uniform vec4 uClD;                                   // the big cloud between the eye and things
uniform vec3 uClR;
uniform vec2 uClE;
uniform float uClF;
uniform mat4 uShadowMS, uShadowM0, uShadowM1;
uniform vec4 uShadowTS, uShadowT0, uShadowT1;        // 1/w, 1/h, metres a texel, bias
uniform sampler2D tNz, uEnv, uHorizon, uClT;
uniform sampler2DShadow uShadowS, uShadow0, uShadow1;
