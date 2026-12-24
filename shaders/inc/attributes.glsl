in vec3 position,normal;in vec2 uv;uniform mat4 modelMatrix,viewMatrix,projectionMatrix;uniform vec3 cameraPosition;
#ifdef USE_INSTANCING
in mat4 instanceMatrix;
#endif
