// Render a translucent sheet with gravity-driven fronts, narrow runs and a
// specular meniscus. Only the two front positions come from the Blood clock.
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
 // Distance to the liquid, positive inside. Vary the neck independently
 // of the bead, so the film can spread around the rounded end of a run.
 float joinFilm(float a,float b,float k){
 float h=max(k-abs(a-b),0.)/k;
 return max(a,b)+h*h*k*.25;
 }
 float run(vec2 p,float freq,float seed,float t){
 float id=floor(p.x*freq);
 float r=hash(vec2(id,seed));
 float rad=(.056+.114*hash(vec2(id,seed+2.)))/freq;
 float fall=.024+.31*r*r+.025*r*sin(t*5.+id);
 float x=(fract(p.x*freq)-.5-.17*sin(id*37.+seed))/freq;
 x+=.004*sin(p.y*29.+id)+.002*sin(p.y*61.+t);
 float y=p.y-fall;
 float neck=rad*(.46+.19*sin(17.*p.y+id)+.35*smoothstep(-.04,.0,y));
 float tube=neck-length(vec2(x,max(0.,y)));
 float bead=rad*1.38-length(vec2(x,y*.83));
 return joinFilm(tube,bead,.009);
 }
 float front(vec2 p,float lead,float seed,float t){
 p.y-=lead*1.58-.53;
 float edge=.125*noise(vec2(p.x*5.,seed))+.028*noise(vec2(p.x*17.,seed+t*.65))-p.y;
 edge=joinFilm(edge,run(p,6.,seed,t),.046);
 return joinFilm(edge,run(p,13.,seed+5.,t),.014);
 }
 void main(){
 float t=state.z;
 vec2 p=uv*vec2(state.w,1.);
 float d=min(front(p,state.x,5.,t),-front(p,state.y,12.,t));
 if(d<-.003)discard;
 vec2 q=p-vec2(0.,.32*t);
 float veins=noise(q*vec2(32.,4.));
 float eddy=noise(q*vec2(8.,3.)+veins*.32);
 float strands=noise(q*vec2(280.,12.)+eddy*3.);
 float depth=.25+.46*eddy+.27*veins+.11*strands+.065*noise(q*110.);
 float bead=exp(-abs(d-.008)*92.);
 depth+=bead*.38;
 vec3 pigment=mix(vec3(.82,.024,.032),vec3(.115,.001,.011),smoothstep(.17,1.15,depth));
 float shine=exp(-abs(d-.0038)*615.)*(.15+.64*veins)+.09*exp(-abs(d-.009)*230.);
 vec2 grain=q*42.;
 float r=length(fract(grain)-.5);
 float bubbles=step(.944,hash(floor(grain)))*exp(-abs(r-.114)*69.);
 pigment+=vec3(1.,.73,.68)*(shine+.32*bubbles+.10*pow(strands,8.));
 gl_FragColor=vec4(pigment,smoothstep(-.002,.002,d)*clamp(.45+.49*depth,.52,.96));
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
        gl.clear(gl.COLOR_BUFFER_BIT);
        gl.uniform4f(canvas.state, flow(t, 0), flow(t, 1), t, w / h);
        gl.drawArrays(gl.TRIANGLES, 0, 3);
        requestAnimationFrame(frame);
    }
    requestAnimationFrame(frame);
}
