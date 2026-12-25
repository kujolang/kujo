import { liquid } from "./liquid.js";
export function spill(canvas, flow, reduced) {
    if (!canvas.hidden) return;
    const gl = canvas.getContext("webgl", { alpha: true, premultipliedAlpha: false, antialias: false });
    const start = performance.now();
    canvas.hidden = false;
    const finish = () => {
        canvas.hidden = true;
        canvas.style.opacity = "";
        canvas.style.background = "";
        canvas.onpointerdown = null;
    };
    canvas.onpointerdown = finish;
    if (reduced || !gl) {
        canvas.style.background = "radial-gradient(#780010cc,#350004ee)";
        setTimeout(finish, 900);
        return;
    }
    if (!canvas.program) {
        const program = gl.createProgram();
        function attach(type, code) {
            const shader = gl.createShader(type);
            gl.shaderSource(shader, code);
            gl.compileShader(shader);
            if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS))
                throw Error(gl.getShaderInfoLog(shader));
            gl.attachShader(program, shader);
            gl.deleteShader(shader);
        }
        attach(
            gl.VERTEX_SHADER,
            "attribute vec2 p;varying vec2 uv;void main(){uv=vec2(.5)+p*vec2(.5,-.5);gl_Position=vec4(p,0.,1.);}",
        );
        attach(
            gl.FRAGMENT_SHADER,
            `
 precision highp float;
 varying vec2 uv;
 uniform vec4 state;
 float hash(vec2 p){
 vec3 a=fract(p.xyx*vec3(.1031,.11369,.13787));
 a+=dot(a,a.yzx+19.19);
 return fract((a.x+a.y)*a.z);
 }
 float noise(vec2 p){
 vec2 a=floor(p),b=fract(p);b=b*b*(3.-2.*b);
 return mix(mix(hash(a),hash(a+vec2(1,0)),b.x),
 mix(hash(a+vec2(0,1)),hash(a+1.),b.x),b.y);
 }
 uniform sampler2D thickness;
 uniform vec2 texel;
 float layer(vec2 p){return texture2D(thickness,p).r;}
 void main(){
 float t=state.z;
 vec2 p=uv*vec2(state.w,1.);
 // Fine eddies shear around the slower columns of the moving film.
 vec2 q=p-vec2(0.,t*.68);
 float wake=noise(q*vec2(16.,4.)+noise(p*12.));
 float streak=noise(q*vec2(85.,7.)+wake*3.);
 vec2 offset=vec2(wake-.5,streak-.5)*.009;
 vec2 u=uv+offset/vec2(state.w,1.);
 // Narrow rivulets race ahead and leave short-lived beads on the glass.
 float lane=floor(p.x*14.);
 float r=hash(vec2(lane,3.));
 float elapsed=t-.08-.32*r;
 float head=elapsed*(.45+r*.62+.54*elapsed);
 float sx=(fract(p.x*14.)-.28-.46*hash(vec2(lane,7.)))/14.+.002*sin(31.*p.y+lane);
 float radius=.004+.01*r;
 vec2 local=vec2(sx,(p.y-head)*.79)/radius;
 float drop=1.-length(local);
 float tail=(.28-.042*abs(local.y))-abs(local.x);
 float bead=max(drop,local.y<0.?tail:-1.);
 float h=max(layer(u),.68*smoothstep(0.,.54,bead));
 if(h<.012) discard;
 vec2 dx=vec2(texel.x,0.),dy=vec2(0.,texel.y);
 vec2 slope=vec2(layer(u+dx)-layer(u-dx),layer(u+dy)-layer(u-dy));
 if(bead>0. && layer(u)<.19) slope=-clamp(local,-1.,1.)*.46;
 float rim=length(slope);
 vec3 normal=normalize(vec3(slope*3.7+offset*8.,1.));
 vec3 ray=reflect(vec3(0.,0.,-1.),normal);
 float depth=h*(.72+.48*wake+.22*streak)+.16*rim;
 // Red transmits through thin patches, nearly black where streams overlap.
 vec3 pigment=vec3(.91,.038,.031)*exp(-depth*vec3(1.65,5.,4.))+vec3(.036,.002,.009);
 float reflection=exp(-abs(ray.y+.54)*38.)*(1.-smoothstep(.0,.97,abs(ray.x)))*.22;
 float glint=pow(max(dot(normal,normalize(vec3(-.4,-.55,1.))),0.),66.);
 float edge=exp(-abs(h-.11)*33.)*min(1.,rim*5.);
 pigment+=vec3(1.,.81,.7)*(reflection+glint*.72+edge*.34);
 float opacity=(1.-exp(-depth*3.9))*smoothstep(.012,.064,h);
 if(state.y>0.) opacity=smoothstep(.076,.123,h)*(.36+.6*smoothstep(.1,.54,depth));
 gl_FragColor=vec4(pigment,min(.985,opacity+.46*edge)*(1.-smoothstep(.86,1.,state.y)));
 }`,
        );
        gl.linkProgram(program);
        if (!gl.getProgramParameter(program, gl.LINK_STATUS)) throw Error(gl.getProgramInfoLog(program));
        gl.useProgram(program);
        const buf = gl.createBuffer();
        gl.bindBuffer(gl.ARRAY_BUFFER, buf);
        gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW);
        const loc = gl.getAttribLocation(program, "p");
        gl.enableVertexAttribArray(loc);
        gl.vertexAttribPointer(loc, 2, gl.FLOAT, false, 0, 0);
        canvas.program = program;
        canvas.state = gl.getUniformLocation(program, "state");
    }
    const film = liquid(innerWidth / innerHeight, flow);
    if (!canvas.layer) {
        canvas.layer = gl.createTexture();
        gl.bindTexture(gl.TEXTURE_2D, canvas.layer);
        gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
        gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
        gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
        gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
        gl.pixelStorei(gl.UNPACK_ALIGNMENT, 1);
    }
    gl.uniform2f(gl.getUniformLocation(canvas.program, "texel"), 1 / film.width, 1 / film.height);
    gl.texImage2D(
        gl.TEXTURE_2D,
        0,
        gl.LUMINANCE,
        film.width,
        film.height,
        0,
        gl.LUMINANCE,
        gl.UNSIGNED_BYTE,
        null,
    );
    function frame(now) {
        if (canvas.hidden || canvas.onpointerdown !== finish) return;
        const t = (now - start) / 1000;
        if (t >= 3.8) return finish();
        const scale = Math.min(devicePixelRatio, 1.5, Math.sqrt(1200000 / (innerWidth * innerHeight)));
        const w = Math.round(innerWidth * scale),
            h = Math.round(innerHeight * scale);
        if (canvas.width !== w || canvas.height !== h) {
            canvas.width = w;
            canvas.height = h;
            gl.viewport(0, 0, w, h);
        }
        gl.texSubImage2D(
            gl.TEXTURE_2D,
            0,
            0,
            0,
            film.width,
            film.height,
            gl.LUMINANCE,
            gl.UNSIGNED_BYTE,
            film.advance(t),
        );
        gl.clear(gl.COLOR_BUFFER_BIT);
        gl.uniform4f(canvas.state, flow(t, 0), flow(t, 1), t, w / h);
        gl.drawArrays(gl.TRIANGLES, 0, 3);
        requestAnimationFrame(frame);
    }
    requestAnimationFrame(frame);
}
