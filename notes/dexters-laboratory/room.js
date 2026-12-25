import * as T from "three";
import { RoundedBoxGeometry } from "three/addons/geometries/RoundedBoxGeometry.js";
import { RoomEnvironment } from "three/addons/environments/RoomEnvironment.js";

export function makeRoom(canvas, bay, images, pose, slides) {
    const renderer = new T.WebGLRenderer({
        canvas,
        antialias: true,
        powerPreference: "high-performance",
    });
    const scene = new T.Scene(),
        camera = new T.PerspectiveCamera(43, 1, 0.025, 60);
    const env = new RoomEnvironment(),
        pm = new T.PMREMGenerator(renderer);
    scene.environment = pm.fromScene(env, 0.04, 0.1, 100, { size: 64 }).texture;
    scene.environmentIntensity = 0.38;
    pm.dispose();
    env.dispose();
    scene.background = new T.Color(0x37433e);
    scene.fog = new T.FogExp2(0xb88d66, 0.027);
    const vector = (...args) => new T.Vector3(...args);
    const mat = (color, metalness = 0, roughness = 0.6) =>
        new T.MeshStandardMaterial({ color, metalness, roughness });
    const flat = (color) => new T.MeshBasicMaterial({ color });
    const steel = mat(0xb4ada0, 0.88, 0.26),
        black = mat(0x191a19, 0.32),
        rubber = mat(0x161412),
        cream = mat(0xe6d8bc, 0.12, 0.41),
        teal = mat(0x446a65, 0.23),
        dark = mat(0x253e3c, 0.26),
        gold = mat(0xc48c42, 0.76, 0.32),
        wood = mat(0x8b4822, 0.1),
        glass = mat(0x9bccc1, 0.3, 0.18),
        white = flat(0xfff6dd);
    glass.transparent = true;
    glass.opacity = 0.16;
    glass.depthWrite = false;
    function add(parent, obj, x, y, z) {
        parent.add(obj);
        obj.position.set(x, y, z);
        return obj;
    }
    function group(parent, ...xyz) {
        return add(parent, new T.Group(), ...xyz);
    }
    function mesh(parent, g, m, ...xyz) {
        return add(parent, new T.Mesh(g, m), ...xyz);
    }
    const cube = new T.BoxGeometry(),
        panel = new T.PlaneGeometry();
    function box(p, m, x, y, z, w, h, d, r = 0) {
        const b = mesh(p, r ? new RoundedBoxGeometry(w, h, d, 2, r) : cube, m, x, y, z);
        if (!r) b.scale.set(w, h, d);
        return b;
    }
    function cyl(p, m, x, y, z, r, h, b = r) {
        return mesh(p, new T.CylinderGeometry(r, b, h, 32), m, x, y, z);
    }
    function face(p, m, x, y, z, w, h) {
        let a = mesh(p, panel, m, x, y, z);
        a.scale.set(w, h, 1);
        return a;
    }
    function table(p, m, x, y, z, w, h) {
        let a = face(p, m, x, y, z, w, h);
        a.rotation.x = -Math.PI / 2;
        return a;
    }
    function texture(w, h, paint) {
        let c = document.createElement("canvas");
        c.width = w;
        c.height = h;
        paint(c.getContext("2d"), w, h);
        let t = new T.CanvasTexture(c);
        t.colorSpace = T.SRGBColorSpace;
        t.anisotropy = 4;
        return t;
    }
    function imageMap(img) {
        let t = new T.Texture(img);
        t.colorSpace = T.SRGBColorSpace;
        t.needsUpdate = true;
        t.anisotropy = 4;
        return t;
    }
    function print(p, text, x, y, z, w, h, bg = "#223734", ink = "#f2dfb4") {
        let map = texture(512, 96, (c) => {
            c.fillStyle = bg;
            c.fillRect(0, 0, 512, 96);
            c.fillStyle = ink;
            c.font = "bold 48px monospace";
            c.textAlign = "center";
            c.fillText(text, 256, 65, 490);
        });
        return face(p, new T.MeshBasicMaterial({ map }), x, y, z, w, h);
    }
    const shade = texture(128, 128, (c) => {
        let g = c.createRadialGradient(64, 64, 4, 64, 64, 64);
        g.addColorStop(0, "#100700ed");
        g.addColorStop(0.58, "#17090299");
        g.addColorStop(1, "#160a0000");
        c.fillStyle = g;
        c.fillRect(0, 0, 128, 128);
    });
    const shadow = new T.MeshBasicMaterial({ map: shade, transparent: true, depthWrite: false });
    function contact(x, z, w, h, y = 0.004) {
        table(scene, shadow, x, y, z, w, h);
    }
    scene.add(new T.HemisphereLight(0xffe9ce, 0xcca280, 0.57));
    const sun = add(scene, new T.DirectionalLight(0xffbd79, 3.1), -6, 3, -4);
    add(scene, new T.PointLight(0xffbb69, 6, 8), -2, 1.7, -2);
    add(scene, new T.PointLight(0xfff1da, 1.3, 2), 0, 0.45, 0);
    // Venetian light in world space, shared across furniture and architecture.
    for (let m of [steel, cream, teal, dark, wood, black, rubber, gold]) {
        m.onBeforeCompile = (s) => {
            s.vertexShader =
                "varying vec3 world;\n" +
                s.vertexShader.replace(
                    "#include <project_vertex>",
                    "#include <project_vertex>\nworld=(modelMatrix*vec4(transformed,1.)).xyz;",
                );
            s.fragmentShader =
                "varying vec3 world;\n" +
                s.fragmentShader.replace(
                    "#include <opaque_fragment>",
                    `
 float bands=smoothstep(.12,.23,abs(fract(4.3*(world.y+.25*world.x+.12*world.z))-.5));
 outgoingLight*=mix(vec3(.38,.43,.47),vec3(1.3,1.03,.8),bands)*(1.-.28*smoothstep(0.,3.,world.x));
 #include <opaque_fragment>`,
                );
        };
    }
    // Window wall and corridor
    const sky = new T.MeshBasicMaterial({ map: imageMap(bay), fog: false });
    const windows = group(scene, -3.5, 0, -4.4);
    windows.rotation.y = 0.37;
    face(windows, sky, 1.52, 1.45, -2, 13, 5.3);
    box(windows, dark, 0, -0.4, 0, 8, 1.15, 0.2);
    box(windows, cream, 0, 0.18, 0, 8, 0.07, 0.36);
    for (let j = -4; j <= 4; j++) box(windows, steel, j, 0.98, 0, 0.045, 4, 0.09);
    for (let j = 0; j < 24; j++)
        box(windows, steel, 0, 0.29 + j * 0.115, 0.09, 8, 0.025, 0.115).rotation.x = 0.23;
    box(scene, teal, 3, 1, -8, 11, 5, 0.2);
    box(scene, dark, 5, 1, -2, 0.15, 5, 14);
    box(scene, dark, 0, 3, -3, 14, 0.2, 14);
    box(scene, steel, 0, -1.12, -2, 14, 0.1, 14);
    for (let i = -6; i <= 6; i++) box(scene, dark, i, -1.06, -3, 0.012, 0.005, 12);
    for (let z = -7; z < 1; z += 2)
        for (let x = -3; x < 5; x += 3) box(scene, white, x, 2.86, z, 1.6, 0.04, 0.38);
    for (let x of [-0.75, 0.42, 1.68, 2.94, 4.2]) {
        box(scene, steel, x, 0.94, -4.95, 0.055, 4, 0.11);
        if (x !== 4.2) box(scene, glass, x + 0.57, 0.94, -4.95, 1.12, 4, 0.025);
    }
    for (let y of [-0.84, 0.33, 2.15]) box(scene, steel, 1.73, y, -4.95, 5, 0.055, 0.1);
    box(scene, steel, 0.28, 0.33, -4.86, 0.03, 0.45, 0.07);
    print(scene, "TRACE LAB   /   03", -0.16, 1.35, -4.87, 0.79, 0.15);
    function cabinet(x, z, count) {
        for (let j = 0; j < count; j++) {
            const p = group(scene, x + j * 0.87, 0, z);
            box(p, dark, 0, -0.53, 0, 0.86, 1, 0.78);
            box(p, steel, 0, 0, 0, 0.87, 0.09, 0.85);
            for (let k = 0; k < 4; k++) {
                box(p, teal, 0, -0.2 - 0.225 * k, 0.397, 0.82, 0.207, 0.032, 0.012);
                box(p, steel, 0, -0.16 - 0.225 * k, 0.43, 0.27, 0.023, 0.045);
            }
            for (let k = 0; k < 3; k++) {
                let b = group(p, -0.31 + 0.135 * k, 0.044, 0.1 * (j % 2)),
                    h = 0.15 + 0.07 * ((k + j) % 3);
                cyl(b, k === 1 ? wood : teal, 0, h / 2, 0, 0.055, h);
                cyl(b, cream, 0, h + 0.025, 0, 0.034, 0.06);
                cyl(b, black, 0, h + 0.062, 0, 0.041, 0.025);
                cyl(b, cream, 0, h * 0.45, 0, 0.056, 0.07);
            }
        }
    }
    cabinet(-3.55, -3.1, 3);
    cabinet(1.38, -3.66, 5);
    cabinet(-1, -7.2, 6);
    for (let x of [1.6, 2.7, 3.8]) {
        box(scene, dark, x, 1.5, -4.03, 1.06, 1.24, 0.51);
        for (let j = 0; j < 3; j++) {
            box(scene, steel, x, 1 + j * 0.38, -3.73, 1, 0.025, 0.45);
            for (let i = 0; i < 6; i++)
                cyl(
                    scene,
                    i % 3 ? cream : wood,
                    x - 0.39 + i * 0.15,
                    1.13 + j * 0.38,
                    -3.66,
                    0.053,
                    0.22,
                );
        }
        box(scene, glass, x, 1.5, -3.45, 1.05, 1.2, 0.03);
        box(scene, steel, x, 1.5, -3.43, 0.025, 1.24, 0.04);
    }
    for (let x of [-1.94, 1.72]) {
        cyl(scene, black, x, -0.29, -2.18, 0.265, 0.1);
        cyl(scene, steel, x, -0.66, -2.18, 0.04, 0.69);
        mesh(scene, new T.TorusGeometry(0.226, 0.015, 8, 40), steel, x, -0.77, -2.18).rotation.x =
            Math.PI / 2;
        for (let j = 0; j < 5; j++)
            box(group(scene, x, -1, -2.18), black, 0, 0, 0, 0.61, 0.045, 0.04).rotation.y = j * 0.63;
    }
    // Brushed worktop with a streaked window reflection.
    const top = mat(0xffffff, 0.56, 0.34);
    top.map = texture(1536, 768, (c, w, h) => {
        let g = c.createLinearGradient(0, 0, w, 0);
        ["#403126", "#bf8960", "#ffd196", "#886954", "#b6a290", "#786559", "#493c30"].forEach((v, i) =>
            g.addColorStop(i / 6, v),
        );
        c.fillStyle = g;
        c.fillRect(0, 0, w, h);
        let seed = 981;
        const rand = () => (seed = (seed * 16807) % 2147483647) / 2147483647;
        for (let i = 0; i < 30000; i++) {
            c.fillStyle = rand() < 0.55 ? "#fff6da10" : "#1d130e12";
            c.fillRect(rand() * w, rand() * h, rand() * 190, rand() * 1.5);
        }
        c.rotate(-0.34);
        c.fillStyle = "#412a1f50";
        for (let j = -1; j < 19; j++) c.fillRect(-300, j * 94, 2100, 42);
    });
    box(scene, steel, 0, -0.095, 0, 6.4, 0.18, 2.6, 0.035);
    table(scene, top, 0, 0, 0, 6.36, 2.56);
    for (let x of [-2.8, 2.8]) box(scene, dark, x, -0.6, 0, 0.7, 0.91, 2.42);
    const stage = group(scene, 0, 0, 0.23);
    stage.name = "inspect";
    box(stage, black, 0, 0.027, 0, 1.87, 0.055, 1.61, 0.025);
    box(stage, steel, 0, 0.063, 0, 1.84, 0.05, 1.58, 0.02);
    box(stage, white, 0, 0.09, 0, 1.65, 0.018, 1.39, 0.01);
    for (let x of [-0.875, 0.875])
        for (let z of [-0.735, 0.735]) {
            cyl(stage, black, x, 0.09, z, 0.019, 0.006);
            box(stage, steel, x, 0.094, z, 0.027, 0.002, 0.004);
        }
    contact(0, 0.25, 2.8, 2.3);
    const carrier = group(scene, 0, 0.104, 0.23);
    carrier.name = "inspect";
    const oldCard = table(carrier, flat(0xffffff), 0, 0.006, 0, 1.12, 1.12);
    const card = table(carrier, flat(0xffffff), 0, 0.006, 0, 1.12, 1.12);
    box(carrier, glass, 0, 0, 0, 1.2, 0.011, 1.15);
    const rack = group(scene, -1.21, 0, -0.8);
    rack.name = "drawer";
    rack.rotation.y = 0.19;
    contact(-1.21, -0.8, 1.68, 1.2);
    box(rack, wood, 0, 0.125, 0, 1.02, 0.25, 0.66, 0.02);
    box(rack, black, 0, 0.252, 0, 0.96, 0.01, 0.58);
    const lid = group(rack, 0, 0.26, -0.33);
    box(lid, wood, 0, 0.035, 0.33, 1.025, 0.07, 0.67, 0.013);
    box(lid, mat(0x462412), 0, -0.004, 0.33, 0.934, 0.014, 0.57);
    box(rack, gold, 0, 0.19, 0.34, 0.14, 0.13, 0.025, 0.01);
    box(rack, black, 0, 0.19, 0.356, 0.032, 0.038, 0.008);
    const numLabel = (i) => String(i + 1).padStart(2, "0");
    const slots = [];
    for (let i = 0; i < 12; i++) {
        const piece = group(rack, (i - 5.5) * 0.077, 0.325, 0);
        box(piece, steel, 0, 0, 0, 0.022, 0.277, 0.48, 0.01);
        box(piece, cream, 0, 0.14, 0, 0.049, 0.012, 0.47);
        box(piece, wood, 0, -0.036, 0.252, 0.044, 0.066, 0.018);
        print(piece, numLabel(i), 0, 0.058, 0.245, 0.056, 0.027, "#f5dfba", "#1f1a12");
        piece.name = "slide" + (i + 1);
        slots.push(piece);
    }
    // Binocular microscope
    const scope = group(scene, -1.86, 0, 0.02);
    scope.name = "inspect";
    scope.rotation.y = 0.77;
    contact(-1.85, 0.08, 1.53, 1.68);
    box(scope, rubber, 0, 0.04, 0, 0.67, 0.08, 1, 0.04);
    box(scope, cream, 0, 0.129, 0, 0.7, 0.165, 1.04, 0.075);
    box(scope, cream, 0, 0.56, -0.35, 0.32, 0.9, 0.28, 0.075).rotation.x = -0.12;
    box(scope, cream, 0, 1, -0.11, 0.32, 0.24, 0.66, 0.085).rotation.x = -0.12;
    cyl(scope, black, 0, 0.24, 0.15, 0.175, 0.07);
    cyl(scope, white, 0, 0.283, 0.15, 0.116, 0.02);
    box(scope, rubber, 0, 0.465, 0.14, 0.65, 0.075, 0.52, 0.012);
    box(scope, steel, 0, 0.51, 0.14, 0.44, 0.017, 0.22);
    cyl(scope, black, 0, 0.526, 0.14, 0.09, 0.02);
    for (let i of [-1, 1]) {
        for (let j = 0; j < 3; j++)
            cyl(
                scope,
                j === 1 ? steel : black,
                i * (0.19 + j * 0.053),
                0.38,
                -0.277,
                0.12 - j * 0.018,
                0.067,
            ).rotation.z = Math.PI / 2;
        const eye = group(scope, 0.098 * i, 1.15, 0.04);
        eye.rotation.x = 0.76;
        cyl(eye, cream, 0, 0.04, 0, 0.095, 0.26);
        cyl(eye, rubber, 0, 0.25, 0, 0.066, 0.24);
        cyl(eye, steel, 0, 0.31, 0, 0.068, 0.015);
        cyl(eye, black, 0, 0.371, 0, 0.078, 0.063);
    }
    cyl(scope, black, 0, 0.895, 0.145, 0.15, 0.16);
    cyl(scope, steel, 0, 0.815, 0.145, 0.197, 0.055);
    for (let j = -1; j < 2; j++) {
        const lens = group(scope, 0.107 * j, 0.796, 0.16);
        lens.rotation.z = 0.56 * j;
        cyl(lens, steel, 0, -0.08, 0, 0.054, 0.17, 0.043);
        cyl(lens, black, 0, -0.17, 0, 0.044, 0.02);
        cyl(lens, j ? gold : teal, 0, -0.134, 0, 0.05, 0.02);
    }
    const crt = group(scene, 1.81, 0, -0.24);
    crt.name = "wall";
    crt.rotation.y = -0.43;
    contact(1.88, -0.18, 2.19, 1.74);
    box(crt, cream, 0, 0.07, 0, 1.17, 0.12, 0.84, 0.045);
    cyl(crt, black, 0, 0.161, 0, 0.31, 0.09);
    box(crt, cream, 0, 0.81, -0.16, 1.28, 1.08, 0.95, 0.105);
    box(crt, cream, 0, 0.815, 0.29, 1.49, 1.245, 0.28, 0.055);
    box(crt, rubber, 0, 0.855, 0.43, 1.296, 0.941, 0.046, 0.022);
    // Thin phosphor lines and an optical reticle over the live specimen feed.
    const screen = face(crt, flat(0xffffff), 0, 0.855, 0.456, 1.237, 0.879);
    const reticle = texture(800, 560, (c) => {
        c.fillStyle = "#21444915";
        for (let i = 0; i < 560; i += 4) c.fillRect(0, i, 800, 1);
        c.strokeStyle = "#0cb7b4";
        c.lineWidth = 3;
        for (let x of [30, 770])
            for (let y of [30, 530]) {
                c.beginPath();
                c.moveTo(x + (400 - x) * 0.12, y);
                c.lineTo(x, y);
                c.lineTo(x, y + (280 - y) * 0.16);
                c.stroke();
            }
        c.fillStyle = "#1e5353";
        c.font = "bold 20px monospace";
        c.fillText("CAM  01     /     LIVE", 54, 510);
    });
    face(
        crt,
        new T.MeshBasicMaterial({ map: reticle, transparent: true }),
        0,
        0.855,
        0.458,
        1.237,
        0.879,
    );
    for (let j = 0; j < 5; j++)
        cyl(crt, steel, 0.14 + j * 0.088, 0.285, 0.447, 0.023, 0.028).rotation.x = Math.PI / 2;
    box(crt, flat(0xbfff83), 0.6, 0.28, 0.44, 0.059, 0.017, 0.02);
    print(crt, "OPTIC    240", -0.444, 0.288, 0.436, 0.346, 0.068, "#625848");
    const keyboard = group(scene, 1.92, 0, 0.91);
    keyboard.rotation.y = -0.34;
    keyboard.name = "report";
    box(keyboard, cream, 0, 0.044, 0, 1.47, 0.085, 0.46, 0.023);
    for (let i = 0; i < 5; i++)
        for (let j = 0; j < 17; j++)
            if (i !== 4 || j < 4 || j > 10)
                box(
                    keyboard,
                    j >= 14 ? steel : cream,
                    (j - 8) * 0.082,
                    0.101,
                    (i - 2) * 0.08,
                    0.073,
                    0.046,
                    0.068,
                    0.01,
                );
    box(keyboard, cream, -0.09, 0.101, 0.16, 0.55, 0.046, 0.07);
    contact(1.91, 0.78, 2, 0.88);
    const printer = group(scene, 1.45, 0, -3.21);
    printer.name = "report";
    box(printer, cream, 0, 0.23, 0, 0.88, 0.39, 0.66, 0.054);
    box(printer, rubber, 0, 0.225, 0.33, 0.71, 0.073, 0.04);
    const paper = box(printer, white, 0, 0.224, 0.36, 0.6, 0.006, 0.5);
    const lamp = group(scene, 0.766, 0, -0.97);
    cyl(lamp, black, 0, 0.035, 0, 0.168, 0.07);
    cyl(lamp, black, 0.128, 0.448, 0, 0.016, 0.86).rotation.z = -0.32;
    cyl(lamp, steel, 0.036, 0.992, 0, 0.018, 0.594).rotation.z = 1.05;
    cyl(lamp, black, 0.26, 0.866, 0, 0.048, 0.078).rotation.x = Math.PI / 2;
    const hood = group(lamp, -0.25, 1.07, 0);
    hood.rotation.z = -0.42;
    cyl(hood, dark, 0, 0, 0, 0.056, 0.234, 0.174);
    cyl(hood, white, 0, -0.12, 0, 0.164, 0.007);
    add(lamp, new T.PointLight(0xffba60, 0.75, 2), -0.32, 0.88, 0);
    // A small oscillating desk fan on the rear counter.
    const fan = group(scene, -1.49, 0.06, -3.09);
    cyl(fan, dark, 0, 0.03, 0, 0.19, 0.06);
    cyl(fan, steel, 0, 0.22, 0, 0.024, 0.41);
    const rotor = group(fan, 0, 0.45, 0.04);
    for (let j = 0; j < 4; j++) {
        const spoke = group(rotor, 0, 0, 0);
        spoke.rotation.z = (j * Math.PI) / 2;
        box(spoke, teal, 0, 0.12, 0, 0.104, 0.18, 0.021, 0.04);
    }
    for (let k = 1; k < 6; k++)
        mesh(fan, new T.TorusGeometry(k * 0.048, 0.006, 6, 32), steel, 0, 0.45, 0.075);
    for (let j = 0; j < 6; j++)
        box(fan, steel, 0, 0.45, 0.083, 0.48, 0.008, 0.006).rotation.z = (Math.PI * j) / 6;
    cyl(fan, rubber, 0, 0.45, 0.1, 0.042, 0.037).rotation.x = Math.PI / 2;
    const cup = group(scene, -2.59, 0, -0.77);
    cyl(cup, cream, 0, 0.155, 0, 0.119, 0.306, 0.096);
    cyl(cup, mat(0x402112), 0, 0.31, 0, 0.104, 0.006);
    mesh(cup, new T.TorusGeometry(0.074, 0.02, 8, 24), cream, -0.113, 0.16, 0);
    contact(-2.59, -0.77, 0.56, 0.54);
    const wall = group(scene, 0, 1.04, -2.69);
    wall.visible = false;
    box(wall, dark, 0, 0, 0, 2.44, 2.44, 0.11, 0.032);
    const chart = face(wall, flat(0xffffff), 0, 0, 0.061, 2.29, 2.29);
    const strings = group(wall, 0, 0, 0.073);
    function threads(lines) {
        for (const line of strings.children) {
            line.geometry.dispose();
            line.material.dispose();
        }
        strings.clear();
        for (const [x, y, u, v, bad] of lines) {
            const pt = (i, j) => vector(((i - 300) * 2.29) / 600, ((300 - j) * 2.29) / 600, 0.001);
            if (!bad) {
                const start = pt(x, y),
                    end = pt(u, v);
                const thread = mesh(
                    strings,
                    new T.CylinderGeometry(0.003, 0.003, start.distanceTo(end), 8),
                    mat(0x087774),
                    0,
                    0,
                    0.007,
                );
                thread.position.copy(start).lerp(end, 0.5);
                thread.quaternion.setFromUnitVectors(vector(0, 1, 0), end.sub(start).normalize());
                continue;
            }
            const g = new T.BufferGeometry().setFromPoints([pt(x, y), pt(u, v)]);
            const line = new T.Line(
                g,
                bad
                    ? new T.LineDashedMaterial({ color: 0xbb3910, dashSize: 0.035, gapSize: 0.025 })
                    : new T.LineBasicMaterial({ color: 0x026d6b }),
            );
            line.computeLineDistances();
            strings.add(line);
        }
    }
    let tex = new T.CanvasTexture(images);
    tex.colorSpace = T.SRGBColorSpace;
    tex.anisotropy = 8;
    card.material.map = chart.material.map = tex;
    let monitor = tex.clone();
    monitor.repeat.set(0.68, 0.48);
    monitor.offset.set(0.16, 0.26);
    screen.material.map = monitor;
    const ray = new T.Raycaster();
    let startMove = -2000,
        yaw = 0,
        pitch = 0,
        zoom = 1,
        mode = "bench",
        time = 0,
        current = 1,
        transfer = 0,
        previous = 1,
        drawer = 0,
        printTime = 0;
    function view(name) {
        mode = name;
        yaw = 0;
        pitch = 0;
        zoom = 1;
        wall.visible = name === "wall";
        for (const obj of [lamp, rack, scope, crt, printer, keyboard, carrier, stage])
            obj.visible = !wall.visible;
    }
    function orbit(x, y, z) {
        yaw = T.MathUtils.clamp(yaw + x, -0.85, 0.85);
        pitch = T.MathUtils.clamp(pitch + y, -0.1, 1.02);
        zoom = T.MathUtils.clamp(zoom * z, 0.52, 1.35);
    }
    function pick(x, y) {
        const b = canvas.getBoundingClientRect();
        ray.setFromCamera(
            { x: ((x - b.left) / b.width) * 2 - 1, y: 1 - (2 * (y - b.top)) / b.height },
            camera,
        );
        for (let hit of ray.intersectObjects(scene.children, true)) {
            let o = hit.object;
            if (mode === "wall" && o === chart) return [hit.uv.x * 600, (1 - hit.uv.y) * 600];
            while (o && !o.name) o = o.parent;
            if (o && o.visible && mode !== "wall") return o.name;
        }
    }
    function render(now, id, open, reduced) {
        if (!reduced) rotor.rotation.z = now * 0.003;
        const dt = Math.min(0.35, (now - time) / 1000);
        time = now;
        const w = canvas.clientWidth,
            h = canvas.clientHeight;
        if (!w || !h) return;
        const ratio = Math.min(devicePixelRatio, 1.6, Math.sqrt(2100000 / (w * h)));
        if (canvas.width !== Math.floor(w * ratio) || canvas.height !== Math.floor(h * ratio))
            renderer.setSize(w * ratio, h * ratio, false);
        camera.aspect = w / h;
        camera.updateProjectionMatrix();
        if (id !== current) {
            oldCard.material.map?.dispose();
            oldCard.material.map = imageMap(slides[current - 1]);
            oldCard.material.needsUpdate = true;
            previous = current;
            current = id;
            transfer = 1;
            time = now;
            startMove = now;
        }
        const target =
            mode === "wall"
                ? vector(0, 1.04, -2.69)
                : mode === "drawer"
                  ? vector(-1.21, 0.36, -0.8)
                  : vector(0, 0.59, 0);
        const distance =
            (mode === "wall" ? 4.85 : mode === "drawer" ? 2.52 : 3.94) *
            Math.max(1, (mode === "bench" ? 1.41 : 1) / camera.aspect) *
            zoom;
        const theta = pitch + (mode === "wall" ? 0 : mode === "drawer" ? 0.51 : 0.291);
        camera.position.setFromSphericalCoords(distance, Math.PI / 2 - theta, yaw).add(target);
        camera.position.y = Math.min(camera.position.y, 2.69);
        camera.lookAt(target);
        camera.clearViewOffset();
        if (mode === "wall") camera.setViewOffset(w, h, 0, h * 0.055, w, h);
        drawer = reduced ? Number(open) : T.MathUtils.lerp(drawer, Number(open), Math.min(1, dt * 7));
        lid.rotation.x = -1.87 - drawer * 0.29;
        slots.forEach((s, i) => {
            s.visible = i + 1 !== id;
            s.position.y = 0.325 + drawer * (0.042 + 0.022 * (i % 2));
            s.rotation.z = (5.5 - i) * drawer * 0.046;
        });
        transfer = reduced ? 0 : Math.max(0, 1 - (now - startMove) / 1050);
        const outgoing = transfer > 0.5,
            phase = Math.abs(transfer * 2 - 1),
            mix = pose(phase, 0),
            lift = pose(phase, 1);
        const origin = slots[(outgoing ? previous : current) - 1].getWorldPosition(vector());
        carrier.position.lerpVectors(origin, vector(0, 0.104, 0.23), mix);
        carrier.position.y += lift * 0.67;
        carrier.scale.setScalar(0.36 + 0.64 * mix);
        carrier.rotation.z = ((1 - mix) * Math.PI) / 2;
        card.visible = !outgoing;
        oldCard.visible = outgoing;
        paper.position.z = 0.35 + (printTime ? 0.3 * Math.min(1, (now - printTime) / 900) : 0);
        renderer.render(scene, camera);
        return transfer > 0;
    }
    return {
        view,
        orbit,
        pick,
        render,
        threads,
        refresh() {
            tex.needsUpdate = true;
            monitor.needsUpdate = true;
        },
        print() {
            printTime = performance.now();
        },
    };
}
