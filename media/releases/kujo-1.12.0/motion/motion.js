import * as T from 'three';
import { RoundedBoxGeometry } from './node_modules/three/examples/jsm/geometries/RoundedBoxGeometry.js';
const out = document.querySelector('canvas'),
    c = out.getContext('2d'),
    W = 1920,
    H = 1080;
function canvas(w, h) {
    let a = document.createElement('canvas');
    a.width = w;
    a.height = h;
    return a;
}
let gloss = canvas(320, 180),
    preview = canvas(384, 216);
const K = new Image();
K.src = 'K.svg';
await K.decode();
await document.fonts.load('400 60px Departure');
const renderer = new T.WebGLRenderer({
    antialias: true,
    preserveDrawingBuffer: true,
});
renderer.setSize(W, H);
const scene = new T.Scene(),
    cam = new T.PerspectiveCamera(41, 16 / 9, 0.08, 130),
    v = new T.Object3D();
const pi = Math.PI,
    cl = (x) => Math.min(1, Math.max(0, x)),
    S = (x) => cl(x) ** 2 * (3 - 2 * cl(x)),
    E = (x) => 1 - (1 - cl(x)) ** 4,
    lerp = (a, b, p) => a + (b - a) * p,
    hash = (x) => Math.abs(Math.sin(6781 * x) * 1121) % 1;
const mat = new T.ShaderMaterial({
    vertexShader: `varying vec3 N,P;varying float M;
void main(){
mat3 A=mat3(instanceMatrix);
N=normalize(A*(normal/vec3(dot(A[0],A[0]),dot(A[1],A[1]),dot(A[2],A[2]))));
P=(instanceMatrix*vec4(position,1.)).xyz;M=instanceColor.r;
gl_Position=projectionMatrix*viewMatrix*vec4(P,1.);
}`,
    fragmentShader: `varying vec3 N,P;varying float M;
void main(){
vec3 n=normalize(N),dir=normalize(cameraPosition-P),ref=reflect(-dir,n);
float fres=pow(1.-max(0.,dot(n,dir)),3.);
float a=ref.y+.13*sin(4.*ref.x+.21*P.x)+.025*P.z;
float strip=smoothstep(.78,.95,cos(11.*a+ref.z*3.));
float rim=pow(abs(dot(ref,normalize(vec3(.2,.73,.69)))),14.);
float skylight=.5+.5*n.y;
float ao=smoothstep(-3.,.6,P.y);
float shade=(.034+M*(.24+.64*skylight)+fres*.28+(.15+.55*fres)*strip+.5*rim)*(.45+.55*ao);
if(M>1.)shade=M-1.;
shade=mix(shade,.087,smoothstep(12.,57.,length(cameraPosition-P)));
gl_FragColor=vec4(vec3(shade),1.);
}`,
});
function batch(geo, n) {
    let m = new T.InstancedMesh(geo, mat, n);
    m.setColorAt(0, new T.Color());
    m.frustumCulled = false;
    scene.add(m);
    return m;
}
const boxes = batch(new RoundedBoxGeometry(1, 1, 1, 1, 0.055), 240),
    tiles = batch(new T.BoxGeometry(), 4000),
    disks = batch(new T.CylinderGeometry(1, 1, 1, 64), 100),
    rings = batch(new T.TorusGeometry(1, 0.035, 8, 80), 40),
    balls = batch(new T.SphereGeometry(1, 20, 14), 64);
const ink = new T.Color();
function put(m, x, y, z, w, h, d, col = 0.14, rx = 0, ry = 0, rz = 0) {
    v.position.set(x, y, z);
    v.scale.set(w, h, d);
    v.rotation.set(rx, ry, rz);
    v.updateMatrix();
    m.setMatrixAt(m.count, v.matrix);
    m.setColorAt(m.count++, ink.setRGB(col, col, col));
}
const box = (...a) => put(boxes, ...a),
    tile = (...a) => put(tiles, ...a);
function ring(x, y, z, r, col, rx = 0, ry = pi / 2) {
    put(rings, x, y, z, r, r, r, col, rx, ry);
}
function labelTexture(s) {
    let a = canvas(512, 512),
        d = a.getContext('2d');
    d.fillStyle = 'white';
    d.fillRect(0, 0, 512, 512);
    d.fillStyle = 'black';
    d.textAlign = 'center';
    d.textBaseline = 'middle';
    if (s === 'K') {
        d.drawImage(K, 53, 52, 405, 408);
    } else {
        d.font = '400 320px Departure';
        d.fillText(s, 256, 261);
    }
    let tex = new T.CanvasTexture(a);
    tex.anisotropy = 8;
    return new T.MeshBasicMaterial({ map: tex });
}
const tags = ['K', '01', '02', '03'].map(labelTexture);
const parcels = tags.map((material) => {
    let group = new T.Group();
    for (let j = 0; j < 5; j++) {
        let p = new T.Mesh(new T.PlaneGeometry(0.97, 0.97), material);
        if (j === 4) {
            p.rotation.x = -pi / 2;
            p.position.y = 0.552;
        } else {
            p.rotation.y = (pi * j) / 2;
            p.position.set(
                Math.sin(p.rotation.y) * 0.552,
                0,
                Math.cos(p.rotation.y) * 0.552,
            );
        }
        group.add(p);
    }
    scene.add(group);
    return group;
});
function cargo(id, x, y, z, size = 1) {
    box(x, y, z, 1.1 * size, 1.1 * size, 1.1 * size, 1.94);
    let o = parcels[id];
    o.visible = true;
    o.position.set(x, y, z);
    o.scale.setScalar(size);
    tile(x, y - 0.556 * size, z, 1.24 * size, 0.035, 1.24 * size, 1.01);
}
function rail(z, vel, width = 1.45) {
    for (let s of [-1, 1]) {
        tile(0, -0.84, z + s * width * 0.53, 84, 0.48, 0.13, 0.24);
        tile(0, -0.616, z + s * width * 0.53, 84, 0.02, 0.033, 1.78);
    }
    for (let j = -40; j < 50; j++) {
        let x = (j - (vel % 0.76) / 0.76) * 0.76;
        tile(x, -0.688, z, 0.735, 0.208, width, 0.14);
        if ((j + Math.floor(vel / 0.76)) % 4 === 0)
            tile(x, -0.573, z + width * 0.34, 0.24, 0.016, 0.078, 1.8);
    }
}
function gate(x, t, r = 2.56) {
    ring(x, 0, 0, r, 1.96);
    ring(x + 0.24, 0, 0, r + 0.17, 0.4);
    for (let j = 0; j < 48; j++) {
        let a = (j * pi) / 24 + t * 0.64;
        tile(
            x,
            Math.cos(a) * (r + 0.34),
            Math.sin(a) * (r + 0.34),
            j % 4 ? 0.35 : 1,
            0.46,
            0.27,
            j % 6 ? 0.2 : 1.88,
            a,
        );
    }
}
function line3(a, b, w, color) {
    let start = new T.Vector3(...a),
        end = new T.Vector3(...b),
        vec = end.clone().sub(start);
    v.position.copy(start).lerp(end, 0.5);
    v.scale.set(w, w, vec.length());
    v.quaternion.setFromUnitVectors(new T.Vector3(0, 0, 1), vec.normalize());
    v.updateMatrix();
    tiles.setMatrixAt(tiles.count, v.matrix);
    tiles.setColorAt(tiles.count++, ink.setRGB(color, color, color));
}
const cuts = [
    0, 4, 7.2, 10.4, 15.2, 18.4, 21.6, 24.8, 29.6, 33.6, 37.6, 42.4, 46.4, 52.8,
    56.8, 60.8, 64, 68.8,
];
let t, i, u, p;
function track() {
    let speed = t * 6.4;
    if (i === 3 || i === 4 || i === 9 || i === 10) speed = t * 4;
    tile(0, -4.3, 0, 110, 0.5, 84, 0.08);
    for (let j = -20; j < 22; j++) {
        let x = j * 1.8 - (speed % 1.8);
        for (let s of [-1, 1]) {
            let z = s * (i === 0 || i === 8 || i === 9 ? 7 : 5);
            let h = 2.1 + hash(j + Math.floor(speed / 1.8)) * 4;
            tile(x, -3.4 + h / 2, z, 1.55, h, 1.2, 0.1);
            tile(x, h - 3.38, z, 1.5, 0.045, 1.15, 0.32);
            if ((j + Math.floor(speed / 1.8)) % 3 === 0)
                tile(x, h - 3.32, z, 1.16, 0.05, 0.08, 1.91);
            if (i === 2 || i === 7 || i === 12 || i === 15)
                tile(
                    x,
                    5.7,
                    z * 0.52,
                    1.69,
                    0.12,
                    3.6,
                    (j + Math.floor(speed / 1.8)) % 4 === 0 ? 1.96 : 0.1,
                );
        }
    }
    if ([0, 8, 9].includes(i)) {
        for (let j = 0; j < 3; j++) {
            let z = 2.22 * (j - 1);
            rail(z, speed + j * 0.52);
            let x =
                i === 0
                    ? lerp(-j, j === 2 ? 3 : -j, S((u - 0.6) / 2.6))
                    : i === 8
                      ? -3 + 6 * E((u - [1.66, 2.52, 0.94][j]) / 1.32)
                      : 3 - 3 * S((u - j * 0.17) / 1.6);
            if (i === 9) x += 0.5 * (j - 1) * S((u - 2) / 1.5);
            cargo(j + 1, x, 0, z);
        }
    } else if (i === 5) {
        let pts = [
            [-4, 0, 0],
            [-2, 0, 2.3],
            [-2, 0, -2.3],
            [0, 0, 0],
            [0.5, 0, -3.4],
            [2.2, 0, -2],
            [4, 0, 0],
            [2, 0, 2.3],
        ];
        for (let [a, b] of [
            [0, 1],
            [1, 3],
            [3, 7],
            [7, 6],
            [0, 2],
            [2, 4],
            [4, 5],
            [5, 6],
            [2, 3],
            [3, 6],
        ])
            line3(pts[a], pts[b], 0.074, 0.29);
        let path = [0, 1, 3, 6],
            q = cl(u / 2.55) * 2.999;
        pts.forEach(([x, y, z]) =>
            put(disks, x, -1.95, z, 0.46, 3.98, 0.46, 0.34),
        );
        for (let k = 0; k < 3; k++) {
            let a = pts[path[k]],
                d = pts[path[k + 1]],
                b = a.map((v, j) => lerp(v, d[j], cl(q - k)));
            if (q > k) line3(a, b, 0.158, 1.99);
            if (k === Math.floor(q)) cargo(0, b[0], 0.55, b[2], 0.77);
        }
    } else if (i === 11) {
        for (let j = -2; j <= 2; j++) {
            let x = j * 3.3;
            for (let k = 0; k < 6; k++) {
                let y =
                    -2.6 +
                    k * 0.52 +
                    (j === 0 && k >= 3 ? 2.3 * (1 - S((u - 0.45) / 1.65)) : 0);
                put(disks, x, y, 0, 1.47, 0.455, 1.47, 0.29);
                ring(x, y + 0.21, 0, 1.45, k === 3 ? 1.97 : 0.46, pi / 2, 0);
                let a = t * 2 + k * 0.37;
                box(
                    x + 1.48 * Math.cos(a),
                    y,
                    1.48 * Math.sin(a),
                    0.11,
                    0.2,
                    0.11,
                    1.98,
                );
            }
        }
        cargo(0, 0, 2.91 - 2.3 * S((u - 0.45) / 1.65), 0, 0.84);
    } else if (i === 12 || i === 13 || i === 4 || i === 6) {
        for (let j = 0; j < 22; j++)
            for (let k = 0; k < 12; k++) {
                let z = (k - 5.5) * 0.58,
                    x = (j - 10.5) * 0.58;
                let h = 0.13 + hash(1 + j * 23 + k) * 3.8;
                let q = S(
                    (u - 0.2 - j * 0.058 - k * 0.023) /
                        (i === 12 ? 2.56 : 1.12),
                );
                if (i === 4) h = lerp(h, 0.24 + j * 0.19, q);
                if (i === 6)
                    h =
                        0.4 +
                        (0.5 + 0.5 * Math.sin(t * 5 + j * 0.52 + k * 0.38)) *
                            3.2;
                if (i === 12 || i === 13)
                    h = lerp(3.8, i === 12 ? 0.134 : 0.395, q);
                tile(x, h * 0.5 - 2, z, 0.53, h, 0.53, 0.12);
                tile(
                    x,
                    h - 1.99,
                    z,
                    0.53,
                    0.03,
                    0.53,
                    j % 5 === 0 || (q > 0 && q < 1) ? 1.94 : 0.36,
                );
            }
    } else {
        rail(0, speed);
        cargo(0, 0, 0.055 + 0.04 * Math.cos(t * 3), 0);
        if (i === 3 || i === 10 || i === 15) {
            for (let j = -12; j < 14; j++)
                if (j !== 0 && (i !== 15 || j > 0)) {
                    let x = j * 1.61;
                    let z =
                        (j % 3 === 0 ? 1 : 0) * S((u - 1 + x * 0.18) / 1.3) * 3;
                    box(x, -0.02, z, 1.08, 1, 1, 0.28);
                    tile(x, 0.49, z, 0.61, 0.016, 0.33, 1.8);
                }
        }
        if ([1, 2, 7, 10, 14, 15, 16].includes(i)) {
            for (let j = -1; j < 4; j++)
                gate(j * 9 - (speed % 9), t + j, i === 14 ? 1.95 : 2.46);
        }
        if (i === 7) {
            for (let j = 0; j < 112; j++) {
                let x = j * 0.21 - 11,
                    h =
                        0.09 +
                        Math.abs(
                            Math.sin(2 * x + t * 4) * Math.cos(x * 5 - t * 7),
                        ) *
                            (u > 3.7 ? 0.2 : 2.18);
                tile(x, h * 0.5 - 0.5, -1.53, 0.13, h, 0.15, 1.92);
            }
        }
    }
}
const shots = [
    [
        [-1.7, 1.52, 2.15],
        [1.8, 1.7, 4.15],
        [-9, 5, 4],
    ],
    [
        [-2, 1, 3],
        [0, 1.6, 3.4],
        [3, 1.5, 2],
    ],
    [
        [-9, 1.7, 1],
        [-4, 0.9, 0.6],
        [-1.85, 0.54, 1.18],
    ],
    [
        [-5, 3, 2],
        [0.1, 8, 0.6],
        [1.8, 6, 4],
    ],
    [
        [-9, 6, 6],
        [-1, 7, 10],
        [9, 5, 7],
    ],
    [
        [-4, 12, 4],
        [0.1, 13, 1],
        [4, 8, 6],
    ],
    [
        [-7, 2.8, 4],
        [0, 6, 9],
        [6, 4, 6],
    ],
    [
        [-5, 1.4, 1.2],
        [-0.6, 2.1, 4],
        [4, 1.4, 1.34],
    ],
    [
        [-5, 9, 3],
        [0, 12, 0.1],
        [4, 8, 4],
    ],
    [
        [-9, 3, 2],
        [-7, 6, 0.4],
        [-4, 9, 2],
    ],
    [
        [-5, 4, 3],
        [0.1, 6, 1],
        [4, 3, 1.8],
    ],
    [
        [-4, 3, 6],
        [0, 3.5, 7],
        [4, 2.6, 5],
    ],
    [
        [-9, 4, 5],
        [0, 13, 8],
        [7, 4, 6],
    ],
    [
        [8, 6, 4],
        [0, 11, 3],
        [-7, 4, 6],
    ],
    [
        [-6, 1, 1.5],
        [-3, 0.8, 0.5],
        [2, 1.5, 2.5],
    ],
    [
        [-5, 1.2, 1],
        [-2, 1, 0.8],
        [1, 1, 1.72],
    ],
    [
        [3, 0.96, 1.7],
        [0.15, 0.23, 2.1],
        [0, 0.06, 1.45],
    ],
];
const lines = [
    [
        [0, 'ONE ORDER'],
        [1.2, 'THREE REQUESTS'],
        [2.55, '03  /  01  /  02'],
    ],
    [[0, 'Who gets the result?']],
    [[0, 'KUJO 1.12.0']],
    [
        [0, 'Read in batches', 'read_records   /   CSV + JSONL'],
        [1.52, 'Filter out refunds', '[x for x in amounts if x > 0]'],
        [3.1, 'Index by ID', 'Dictionary comprehensions'],
    ],
    [[0, 'Rank the stores', 'group_by    sum_by    top_k']],
    [[0, 'Fewest hops', 'graph_bfs    shortest_path']],
    [[0, 'Exact integer scores', 'vec_dot_int   /   checked arithmetic']],
    [
        [0, 'Fit the context', 'text_chunks    fit_budget'],
        [1.65, 'Live AI callbacks', 'Opt in   /   stream, cancel, replay'],
    ],
    [
        [0, 'Completion order'],
        [1.5, '03'],
        [2.3, '03   01'],
        [3, '03   01   02'],
    ],
    [[0, 'Input order restored', 'Cached + pending promises']],
    [
        [0, 'One file. Ordered writes.', 'Async writes to the same path'],
        [2, 'Validate before writing', 'JSONL batches   /   file alias checks'],
    ],
    [[0, 'Reclaim the connection', 'SQLite rollback   /   MySQL reset']],
    [
        [0, 'Packed arrays', 'Checked VM loops'],
        [2.1, '96.5% less peak memory', 'Sort benchmark   /   538 to 19 MiB'],
    ],
    [[0, '9.62x faster', 'JSON array count   /   777 to 81 ms   /   same Mac']],
    [
        [0, 'Check types', 'kujo check --strict   /   offline API lookup'],
        [1.3, 'Check output', 'kujo test'],
        [2.4, 'Check exit codes', 'Expected failure? Add a .exit file.'],
    ],
    [
        [
            0,
            'Precompile bytecode',
            'VM default   /   Linux x86-64 native preview',
        ],
    ],
    [[0, 'DELIVERED']],
];
function paint(s, x, y, n, w = 1710) {
    c.font = '400 ' + n + 'px Departure';
    c.fillStyle = 'white';
    c.textBaseline = 'middle';
    c.fillText(s, x, y, w);
}
const fade = c.createLinearGradient(0, 610, 0, 1080);
fade.addColorStop(0, '#0000');
fade.addColorStop(0.65, '#000c');
fade.addColorStop(1, 'black');
const edge = c.createRadialGradient(960, 540, 350, 960, 540, 1140);
edge.addColorStop(0, '#0000');
edge.addColorStop(1, '#000a');
window.draw = (time, small) => {
    t = time;
    i = cuts.findLastIndex((x) => x <= t);
    u = t - cuts[i];
    p = u / (cuts[i + 1] - cuts[i]);
    for (let m of [boxes, tiles, disks, rings, balls]) m.count = 0;
    parcels.forEach((o) => (o.visible = false));
    track();
    for (let m of [boxes, tiles, disks, rings, balls])
        if (m.count) {
            m.instanceMatrix.needsUpdate = true;
            m.instanceColor.needsUpdate = true;
        }
    let [a, b, d] = shots[i],
        q = lerp(p, S(p), 0.56);
    const pos = a.map(
        (v, k) => v * (1 - q) ** 2 + 2 * q * (1 - q) * b[k] + q * q * d[k],
    );
    let aim =
        i === 9 ? 3 - 3 * S(u / 1.5) : i === 8 ? -2.6 + 5.2 * S(u / 3) : 0;
    if (i === 0) {
        pos[2] += 2.22 * (1 - S(u / 2));
        pos[0] += -2 + 4 * S(u / 2.5);
        aim = -2 + 4 * S(u / 2.5);
    }
    cam.position.set(pos[0] + (i === 8 || i === 9 ? aim : 0), pos[1], pos[2]);
    cam.lookAt(
        aim,
        -0.3 - (i === 12 || i === 13 ? 0.75 : 0),
        i === 0 ? 2.22 * (1 - S(u / 2)) : 0,
    );
    cam.rotateZ(
        0.075 * Math.sin(t * 1.12) +
            0.12 * Math.cos(p * pi) * (i === 2 || i === 7 || i === 15),
    );
    cam.fov = 43 + 5 * Math.sin(p * pi) + (i === 0 ? 10 : 0);
    cam.updateProjectionMatrix();
    renderer.setClearColor(0x151515);
    renderer.render(scene, cam);
    c.drawImage(renderer.domElement, 0, 0);
    let g = gloss.getContext('2d');
    g.drawImage(out, 0, 0, 320, 180);
    c.save();
    c.globalCompositeOperation = 'screen';
    c.globalAlpha = 0.17;
    c.drawImage(gloss, 0, 0, W, H);
    c.restore();
    c.fillStyle = edge;
    c.fillRect(0, 0, W, H);
    c.fillStyle = fade;
    c.fillRect(0, 610, W, 470);
    let [at, s, desc] = lines[i].findLast((a) => a[0] <= u);
    let e = E((u - at + 0.04) / 0.33);
    c.save();
    c.beginPath();
    c.rect(95, 730, 1740, 318);
    c.clip();
    c.globalAlpha = e;
    paint(s, 102 + (e - 1) * 165, desc ? 844 : 884, desc ? 96 : 115);
    if (desc) paint(desc, 108, 952 + 30 * (1 - e), 46);
    c.restore();
    if (i === 16 && u > 1.24) {
        let f = S((u - 1.24) / 0.46);
        c.save();
        c.globalAlpha = f;
        c.fillStyle = '#090909';
        c.fillRect(0, 0, W, H);
        let w = 312 + 60 * (1 - E((u - 1.24) / 1.15));
        c.fillStyle = 'white';
        c.fillRect(476 - w / 2 - 7, 504 - w / 2 - 7, w + 14, w + 14);
        c.drawImage(K, 476 - w / 2, 504 - w / 2, (w * 1527) / 1536, w);
        paint('KUJO 1.12', 714, 494, 157);
        paint('kujolang.ai', 721, 635, 53);
        c.restore();
    }
    if (small) {
        preview.getContext('2d').drawImage(out, 0, 0, 384, 216);
        return preview.toDataURL('image/jpeg', 0.94);
    }
    return out.toDataURL('image/jpeg', 0.94);
};
