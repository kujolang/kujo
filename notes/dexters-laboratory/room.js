import { Reflector } from "three/addons/objects/Reflector.js";
import * as T from "three";
import { RoundedBoxGeometry } from "three/addons/geometries/RoundedBoxGeometry.js";
import { RoomEnvironment } from "three/addons/environments/RoomEnvironment.js";

export function makeRoom(canvas, bay, images, pose, slides, gallery) {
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
    const sun = add(scene, new T.DirectionalLight(0xffc786, 3.7), -6, 3, -4);
    const fill = add(scene, new T.PointLight(0xffae50, 8, 8), -2, 1.7, -2);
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
 float bands=smoothstep(.05,.21,abs(fract(3.2*(world.y+.25*world.x+.12*world.z))-.5));
 float shade=mix(.55,1.,smoothstep(-.1,.7,world.y));
 float wash=smoothstep(-1.3,2.7,world.x);
 outgoingLight*=mix(vec3(.44,.48,.52),vec3(1.42,1.08,.86),mix(bands,.48,wash))*(1.-.20*wash)*shade;
 #include <opaque_fragment>`,
                );
        };
    }
    // Photographs sit proud of the cork so the pins and prints have parallax.
    box(scene, dark, -5, 1, 0.65, 0.15, 5, 6.4);
    const cork = new T.MeshBasicMaterial({
        map: texture(1024, 512, (c, w, h) => {
            const pixels = c.createImageData(w, h);
            let seed = 43;
            for (let i = 0; i < pixels.data.length; i += 4) {
                seed = (seed * 16807) % 2147483647;
                const grain = seed % 50;
                pixels.data.set([86 + grain, 51 + grain, 27 + grain, 255], i);
            }
            c.putImageData(pixels, 0, 0);
        }),
    });
    const pin = flat(0xb4010f),
        thread = flat(0xf10e1b),
        printShadow = flat(0x412516);
    const printMaps = gallery.map((file) =>
        file.photos.map(
            ({ image }) => new T.MeshBasicMaterial({ map: imageMap(image), color: 0xfff6ea }),
        ),
    );
    for (const side of [-1, 1]) {
        const board = group(scene, side * 4.76, 1.48, 0);
        board.rotation.y = (-side * Math.PI) / 2;
        box(board, wood, 0, 0, 0, 4.64, 2.46, 0.105);
        face(board, cork, 0, 0, 0.055, 4.51, 2.34);
        const thumbtack = (x, y) => {
            cyl(board, pin, x, y, 0.145, 0.032, 0.05).rotation.x = Math.PI / 2;
            cyl(board, white, x - 0.008, y + 0.008, 0.172, 0.008, 0.005).rotation.x = Math.PI / 2;
            return vector(x, y, 0.14);
        };
        function tie(a, b) {
            const mid = a.clone().lerp(b, 0.5);
            mid.y -= 0.027;
            const curve = new T.CatmullRomCurve3([a, mid, b]);
            mesh(board, new T.TubeGeometry(curve, 8, 0.011, 5, false), thread, 0, 0, 0);
            mesh(
                board,
                new T.TubeGeometry(curve, 8, 0.012, 4, false),
                printShadow,
                0.008,
                -0.016,
                -0.014,
            );
        }
        print(
            board,
            side < 0 ? "HOMICIDE   /   VICTIMS" : "HOMICIDE   /   SCENES",
            0,
            1.022,
            0.066,
            1.77,
            0.177,
            "#321817",
        );
        let previous;
        for (const [i, file] of gallery.entries()) {
            const x = (i - 1) * 1.465,
                flip = (i === 1 ? -1 : 1) * -side;
            const mount = (n, dx, y, size, angle, main = false) => {
                const cx = x + dx * flip;
                const card = group(board, cx, y, 0.086);
                card.rotation.z = angle * flip;
                card.name = "case:" + i + ":" + n;
                face(card, printShadow, 0.023, -0.025, -0.012, size + 0.066, size + 0.15);
                face(card, white, 0, 0, 0, size + 0.066, size + 0.15);
                face(card, printMaps[i][n], 0, 0.04, 0.004, size, size);
                print(
                    card,
                    file.photos[n].label,
                    0,
                    -size / 2 - 0.015,
                    0.005,
                    size,
                    main ? 0.114 : 0.089,
                    "#fff6dd",
                    "#271914",
                );
                return thumbtack(
                    cx + (main ? 0.24 : 0) * flip,
                    y + (main ? -1 : 1) * (size / 2 + 0.034),
                );
            };
            const main = mount(side < 0 ? 0 : 1, -0.235, 0.34, 0.8, [0.047, -0.055, 0.08][i], true);
            const scenePin = mount(side < 0 ? 1 : 0, 0.335, -0.644, 0.558, -0.073);
            const sample = mount(2, -0.366, -0.626, 0.535, 0.057);
            const note = group(board, x + 0.46 * flip, 0.43, 0.086);
            note.name = "case:" + i + ":" + (side < 0 ? 0 : 1);
            note.rotation.z = -0.12 * flip;
            const paper = texture(360, 390, (c) => {
                c.fillStyle = ["#ffe390", "#eee8ca", "#ffd19f"][i];
                c.fillRect(0, 0, 360, 390);
                c.fillStyle = "#4a2822";
                c.font = "bold 48px monospace";
                c.fillText(file.number, 20, 62);
                c.fillStyle = "#202a49";
                c.font = "600 65px Caveat";
                c.fillText(file.log[0], 15, 164, 332);
                c.fillText(file.log[1], 27, 246, 316);
                c.fillStyle = "#a51220";
                c.fillRect(19, 260, 288, 6);
                c.font = "600 52px Caveat";
                c.fillText(file.time + "  /  " + file.date.slice(0, 6), 18, 338, 327);
            });
            face(note, printShadow, 0.02, -0.023, -0.01, 0.49, 0.55);
            face(note, new T.MeshBasicMaterial({ map: paper }), 0, 0, 0, 0.49, 0.55);
            const notePin = thumbtack(note.position.x, 0.18);
            for (const end of [notePin, scenePin, sample]) tie(main, end);
            tie(sample, scenePin);
            if (previous) tie(previous, flip === 1 ? sample : notePin);
            previous = flip === 1 ? notePin : sample;
            if (file.photos.length === 4) tie(notePin, mount(3, 0.49, -0.053, 0.291, -0.1));
        }
    }
    // Window wall and corridor
    const sky = new T.MeshBasicMaterial({ map: imageMap(bay), fog: false });
    const windows = group(scene, -3.97, 0, -4.32);
    windows.rotation.y = 0.57;
    face(windows, sky, 1.63, 1.17, -2, 10.0, 5);
    // Amber light at the glass, strongest around the low sun.
    const haze = texture(256, 256, (c) => {
        const g = c.createRadialGradient(128, 128, 1, 128, 128, 128);
        g.addColorStop(0, "#fff5bbef");
        g.addColorStop(0.09, "#ffbb55aa");
        g.addColorStop(0.36, "#ff8e3849");
        g.addColorStop(1, "#ff6a1400");
        c.fillStyle = g;
        c.fillRect(0, 0, 256, 256);
    });
    const flare = add(
        windows,
        new T.Sprite(
            new T.SpriteMaterial({
                map: haze,
                transparent: true,
                blending: T.AdditiveBlending,
                depthWrite: false,
            }),
        ),
        0.94,
        1.52,
        0.19,
    );
    flare.scale.setScalar(4.4);
    box(windows, teal, 3.39, 1.1, 0, 0.2, 4, 0.21);
    for (const x of [-2.55, 0.41, 2.92]) {
        cyl(windows, black, x, 1.57, 0.126, 0.006, 2.71);
        cyl(windows, gold, x, 0.238, 0.126, 0.013, 0.063);
    }

    box(windows, dark, -0.34, -0.4, 0, 7.32, 1.15, 0.2);
    box(windows, cream, -0.34, 0.18, 0, 7.32, 0.07, 0.36);
    for (let j = -4; j <= 3; j++) box(windows, steel, j, 0.98, 0, 0.045, 4, 0.09);
    for (let j = 0; j < 24; j++)
        box(windows, steel, -0.34, 0.29 + j * 0.115, 0.09, 7.32, 0.025, 0.115).rotation.x = 0.23;
    box(scene, teal, 3, 1, -9.7, 16, 5, 0.2);
    // Recessed glass doorway and a lit corridor behind it.
    box(scene, dark, -1.12, 0.96, -5, 0.66, 4, 0.1);
    for (let x of [-0.78, 0.43]) {
        box(scene, dark, x, 0.55, -4.91, 0.105, 3.3, 0.16);
        box(scene, steel, x, 0.55, -4.81, 0.027, 3.3, 0.015);
        box(scene, teal, x, 0.55, -7.6, 0.13, 3.3, 4.55);
    }
    box(scene, dark, -0.17, 2.13, -4.9, 1.32, 0.15, 0.18);
    box(scene, teal, -0.17, 2.65, -4.91, 3, 0.89, 0.14);
    box(scene, cream, -0.18, 0.7, -9.12, 0.94, 2.95, 0.08);
    box(scene, glass, -0.18, 0.94, -9, 0.74, 1.65, 0.05);
    box(scene, dark, -0.18, 0.97, -9.02, 0.73, 1.65, 0.08);
    add(scene, new T.PointLight(0xffe5af, 4.4, 5), 0, 1.9, -6.29);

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
    cabinet(1, -7.2, 4);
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
    const top = mat(0xffffff, 0.46, 0.42);
    top.map = texture(1536, 768, (c, w, h) => {
        let g = c.createLinearGradient(0, 0, w, 0);
        ["#413327", "#b19077", "#f4c891", "#968979", "#bcae99", "#807566", "#554235"].forEach((v, i) =>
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
        c.rotate(-0.29);
        c.fillStyle = "#34291f38";
        for (let j = -1; j < 19; j++) c.fillRect(-300, j * 94, 2100, 42);
    });
    box(scene, steel, 0, -0.095, 0, 6.4, 0.18, 2.6, 0.035);
    table(scene, top, 0, 0, 0, 6.36, 2.56).receiveShadow = true;
    // A low-resolution reflection stretched by the grain of brushed stainless steel.
    const mirror = add(
        scene,
        new Reflector(new T.PlaneGeometry(6.32, 2.55), {
            textureWidth: 384,
            textureHeight: 192,
            multisample: 0,
            clipBias: 0.001,
            shader: {
                ...Reflector.ReflectorShader,
                fragmentShader: Reflector.ReflectorShader.fragmentShader
                    .replace(
                        "vec4 base = texture2DProj( tDiffuse, vUv );",
                        "vec4 base = vec4(0.0); for(int i=-4;i<=4;i++){base += texture2D(tDiffuse,vUv.xy/vUv.w+vec2(float(i)*.003,0.0))/9.0;}",
                    )
                    .replace("vec4( blendOverlay( base.rgb, color ), 1.0 )", "vec4(base.rgb,.32)"),
            },
        }),
        0,
        0.001,
        0,
    );
    mirror.rotation.x = -Math.PI / 2;
    mirror.material.transparent = true;
    mirror.material.depthWrite = false;
    mirror.renderOrder = -2;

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
    const walnut = mat(0xffffff, 0.19, 0.39);
    walnut.map = texture(1024, 256, (c, w, h) => {
        let seed = 37;
        const rand = () => (seed = (seed * 16807) % 2147483647) / 2147483647;
        for (let y = 0; y < h; y++) {
            const streak = rand() * 22 + Math.sin(y * 0.55) * 9 + Math.cos(y * 0.1) * 10;
            c.strokeStyle =
                "rgb(" + (107 + streak) + "," + (53 + streak * 0.62) + "," + (22 + streak * 0.29) + ")";
            c.lineWidth = 3;
            c.beginPath();
            for (let x = 0; x <= w; x += 5) c.lineTo(x, y + Math.sin(x * 0.013 + y * 0.05) * 3);
            c.stroke();
        }
    });
    const edge = mat(0x93b6ae, 0.52, 0.12);
    const slideGlass = mat(0xcdebea, 0.35, 0.12);
    slideGlass.transparent = true;
    slideGlass.opacity = 0.38;
    slideGlass.depthWrite = false;

    rack.name = "drawer";
    rack.rotation.y = 0.19;
    contact(-1.21, -0.8, 1.68, 1.2);
    box(rack, walnut, 0, 0.125, 0, 1.02, 0.25, 0.66, 0.02);
    box(rack, black, 0, 0.252, 0, 0.96, 0.01, 0.58);
    const lid = group(rack, 0, 0.26, -0.33);
    box(lid, walnut, 0, 0.035, 0.33, 1.025, 0.07, 0.67, 0.013);
    box(lid, walnut, 0, -0.004, 0.33, 0.934, 0.014, 0.57);
    for (const x of [-0.478, 0.478]) box(lid, wood, x, -0.014, 0.33, 0.028, 0.023, 0.595, 0.006);
    for (const z of [0.042, 0.614]) box(lid, wood, 0, -0.014, z, 0.945, 0.023, 0.026, 0.006);
    for (const x of [-0.34, 0.34]) {
        cyl(rack, gold, x, 0.265, -0.317, 0.018, 0.142).rotation.z = Math.PI / 2;
        box(rack, gold, x, 0.283, -0.306, 0.135, 0.04, 0.012);
    }

    const clasp = group(rack, 0, 0.19, 0.34);
    clasp.name = "clasp";
    box(clasp, gold, 0, 0, 0, 0.156, 0.134, 0.025, 0.01);
    box(clasp, steel, 0, 0.045, 0.016, 0.097, 0.01, 0.012);
    for (const x of [-0.061, 0.061])
        cyl(clasp, black, x, -0.026, 0.016, 0.006, 0.008).rotation.x = Math.PI / 2;
    box(
        clasp,
        new T.MeshBasicMaterial({ transparent: true, opacity: 0, depthWrite: false }),
        0,
        0,
        0.021,
        0.224,
        0.175,
        0.03,
    );
    // Pull-out keepsake tray. Its contents never enter the exercise journal.
    const secret = group(rack, 0, 0.065, 0.323);
    secret.name = "clasp";
    box(secret, walnut, 0, 0, -0.265, 0.934, 0.081, 0.568, 0.008);
    box(secret, black, 0, 0.043, -0.26, 0.902, 0.009, 0.52);
    for (let j = 0; j < 6; j++) {
        const x = (j - 2.5) * 0.143;
        box(secret, edge, x, 0.05, -0.26, 0.13, 0.011, 0.432, 0.005);
        box(secret, slideGlass, x, 0.059, -0.26, 0.128, 0.008, 0.43);
        box(secret, cream, x, 0.065, -0.083, 0.121, 0.002, 0.063);
        const dot = mesh(
            secret,
            new T.SphereGeometry(0.039, 28, 16),
            mat(0x780307, 0.19, 0.1),
            x,
            0.064,
            -0.286,
        );
        dot.scale.set(0.8 + j * 0.028, 0.23, 1.07);
        table(
            secret,
            new T.MeshBasicMaterial({ map: imageMap(slides[j]) }),
            x,
            0.066,
            -0.145,
            0.043,
            0.043,
        );
    }
    box(secret, walnut, 0, 0.012, 0.026, 0.96, 0.106, 0.032, 0.01);
    box(secret, gold, 0, 0.012, 0.051, 0.166, 0.035, 0.023, 0.008);

    box(rack, black, 0, 0.19, 0.356, 0.032, 0.038, 0.008);
    const numLabel = (i) => String(i + 1).padStart(2, "0");
    const slots = [];
    for (let i = 0; i < 12; i++) {
        const piece = group(rack, (i - 5.5) * 0.077, 0.325, 0);
        box(piece, slideGlass, 0, 0, 0, 0.015, 0.277, 0.48, 0.005);
        box(piece, edge, 0, 0.14, 0, 0.017, 0.006, 0.47);
        box(piece, edge, 0, 0.045, 0.237, 0.017, 0.19, 0.007);
        const bead = mesh(
            piece,
            new T.SphereGeometry(0.045, 20, 14),
            mat(0x7e0715, 0.2, 0.12),
            0,
            0.037,
            0,
        );
        bead.scale.set(0.24, 1, 1.2);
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
        eye.name = "lens";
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
    const keyboard = group(scene, 2.32, 0, 0.91);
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
    contact(2.32, 0.78, 2, 0.88);
    // A folded printout at the near edge of the desk.
    const sheet = group(scene, 1.215, 0.012, 0.71);
    sheet.name = "sheet";
    sheet.rotation.y = -0.19;
    const letter = texture(400, 550, (c) => {
        c.fillStyle = "#fff4d9";
        c.fillRect(0, 0, 400, 550);
        c.fillStyle = "#262222";
        c.font = "bold 38px monospace";
        c.fillText("BLOOD REPORT", 32, 62);
        c.fillStyle = "#981728";
        c.fillRect(30, 84, 340, 9);
        for (let j = 0; j < 14; j++) {
            c.fillStyle = j % 5 === 0 ? "#433937" : "#998f80";
            c.fillRect(32, 127 + j * 25, j % 5 === 0 ? 113 : j % 2 ? 299 : 323, j % 5 === 0 ? 9 : 5);
        }
        c.translate(270, 404);
        c.rotate(-0.24);
        c.strokeStyle = c.fillStyle = "#a4181c";
        c.lineWidth = 5;
        c.strokeRect(-73, -30, 146, 50);
        c.font = "bold 29px monospace";
        c.fillText("FILED", -46, 5);
    });
    box(sheet, cream, 0, 0, 0, 0.46, 0.009, 0.63);
    table(sheet, new T.MeshBasicMaterial({ map: letter }), 0, 0.006, 0, 0.46, 0.63);
    box(sheet, steel, -0.155, 0.012, -0.258, 0.018, 0.006, 0.127, 0.003);
    // A sealed sample tube with a ruby cap behind the light table.
    const vial = group(scene, -0.21, 0, -0.77);
    vial.name = "spill";
    cyl(vial, steel, 0, 0.025, 0, 0.112, 0.046);
    cyl(vial, slideGlass, 0, 0.21, 0, 0.082, 0.36);
    cyl(vial, mat(0x82000c, 0.14, 0.14), 0, 0.161, 0, 0.075, 0.24);
    cyl(vial, cream, 0, 0.142, 0, 0.083, 0.067);
    cyl(vial, mat(0xe10a21, 0.16, 0.29), 0, 0.396, 0, 0.098, 0.092);
    cyl(
        vial,
        new T.MeshBasicMaterial({ transparent: true, opacity: 0, depthWrite: false }),
        0,
        0.24,
        0,
        0.148,
        0.49,
    );
    const printer = group(scene, 1.45, 0, -3.21);
    printer.name = "report";
    box(printer, cream, 0, 0.23, 0, 0.88, 0.39, 0.66, 0.054);
    box(printer, rubber, 0, 0.225, 0.33, 0.71, 0.073, 0.04);
    const paper = box(printer, white, 0, 0.224, 0.36, 0.6, 0.006, 0.5);
    const lamp = group(scene, 0.766, 0, -0.97);
    lamp.name = "lamp";
    cyl(lamp, black, 0, 0.035, 0, 0.168, 0.07);
    cyl(lamp, black, 0.128, 0.448, 0, 0.016, 0.86).rotation.z = -0.32;
    cyl(lamp, steel, 0.036, 0.992, 0, 0.018, 0.594).rotation.z = 1.05;
    cyl(lamp, black, 0.26, 0.866, 0, 0.048, 0.078).rotation.x = Math.PI / 2;
    const hood = group(lamp, -0.25, 1.07, 0);
    hood.rotation.z = -0.42;
    cyl(hood, dark, 0, 0, 0, 0.056, 0.234, 0.174);
    cyl(hood, white, 0, -0.12, 0, 0.164, 0.007);
    const bulb = add(lamp, new T.PointLight(0xffba60, 0.75, 2), -0.32, 0.88, 0);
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
    const cup = group(scene, -1.19, 0, 0.72);
    cup.name = "coffee";
    const breakfast = group(scene, 1.26, 0.07, -0.72);
    breakfast.visible = false;
    breakfast.name = "coffee";
    cyl(breakfast, cream, 0, -0.031, 0, 0.24, 0.035, 0.19);
    mesh(breakfast, new T.TorusGeometry(0.122, 0.064, 24, 48), mat(0xc6803d), 0, 0.043, 0).rotation.x =
        Math.PI / 2;
    mesh(
        breakfast,
        new T.TorusGeometry(0.122, 0.063, 24, 48),
        mat(0x562315, 0.15, 0.2),
        0,
        0.055,
        0,
    ).rotation.x = Math.PI / 2;
    for (let i = 0; i < 39; i++) {
        const t = i * 2.41,
            r = 0.12 + Math.sin(i * 12) * 0.037;
        box(
            breakfast,
            i % 2 ? cream : gold,
            r * Math.cos(t),
            0.116 - 0.01 * Math.abs(Math.sin(i * 12)),
            r * Math.sin(t),
            0.022,
            0.008,
            0.007,
        ).rotation.y = i;
    }

    cyl(cup, cream, 0, 0.155, 0, 0.119, 0.306, 0.096);
    cyl(cup, mat(0x402112), 0, 0.31, 0, 0.104, 0.006);
    mesh(cup, new T.TorusGeometry(0.074, 0.02, 8, 24), cream, -0.113, 0.16, 0);
    contact(-1.19, 0.72, 0.56, 0.54);
    // Small static shadow atlas for the bench. Keep the lamp and neutral light panel separate.
    renderer.shadowMap.enabled = true;
    renderer.shadowMap.type = T.PCFSoftShadowMap;
    sun.castShadow = true;
    Object.assign(sun.shadow.camera, { left: -3, right: 3, top: 2.5, bottom: -2.5, near: 0.2, far: 14 });
    sun.shadow.camera.updateProjectionMatrix();
    sun.shadow.mapSize.set(1024, 1024);
    sun.shadow.normalBias = 0.005;
    sun.shadow.bias = -0.00035;
    sun.shadow.autoUpdate = false;
    sun.shadow.needsUpdate = true;
    for (const item of [crt, scope, keyboard, lamp, rack, cup, stage]) {
        item.traverse((o) => {
            if (o.isMesh && !o.material.transparent && o.material.isMeshStandardMaterial) {
                o.castShadow = true;
                o.receiveShadow = true;
            }
        });
    }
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
    let night = false,
        extension = 0;
    function switchLight() {
        night = !night;
        flare.visible = !night;
        sky.color.set(night ? 0x393058 : 0xffffff);
        sun.intensity = night ? 0.12 : 3.7;
        fill.color.set(night ? 0xff1122 : 0xffae50);
        fill.intensity = night ? 13 : 8;
        bulb.color.set(night ? 0xff1529 : 0xffba60);
        bulb.intensity = night ? 2.65 : 0.75;
        scene.environmentIntensity = night ? 0.08 : 0.38;
        scene.children.find((o) => o.isHemisphereLight).intensity = night ? 0.12 : 0.57;
        return night;
    }
    switchLight();
    let startMove = -2000,
        yaw = 0,
        pitch = 0,
        zoom = 1,
        mode = "bench",
        time = 0,
        current = 0,
        transfer = 0,
        previous = 1,
        drawer = 0,
        printTime = 0;
    function view(name) {
        mode = name;
        sun.shadow.needsUpdate = true;
        cup.visible = name !== "clasp";
        mirror.visible = name === "bench" || name === "drawer";
        breakfast.visible = name === "coffee";
        yaw = 0;
        pitch = 0;
        zoom = 1;
        wall.visible = name === "wall";
        for (const obj of [lamp, rack, scope, crt, printer, keyboard, carrier, stage, sheet, vial])
            obj.visible = !wall.visible;
        if (name === "clasp") {
            scope.visible = false;
            stage.visible = false;
            carrier.visible = false;
        }
        if (name === "coffee") {
            crt.visible = false;
            keyboard.visible = false;
        }
    }
    function orbit(x, y, z) {
        const limit = mode === "bench" ? Math.PI / 2 : 0.85;
        yaw = T.MathUtils.clamp(yaw + x, -limit, limit);
        pitch = T.MathUtils.clamp(pitch + y, -0.1, 1.02);
        zoom = T.MathUtils.clamp(zoom * z, 0.44, 1.35);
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
            let hidden = false;
            for (let parent = o; parent; parent = parent.parent) if (!parent.visible) hidden = true;
            if (hidden) continue;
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
        if (!current) current = id;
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
            mode === "clasp"
                ? vector(-1.14, 0.2, -0.46)
                : mode === "coffee"
                  ? vector(1.26, 0.07, -0.72)
                  : mode === "wall"
                    ? vector(0, 1.04, -2.69)
                    : mode === "drawer"
                      ? vector(-1.21, 0.36, -0.8)
                      : vector(0, 0.59, 0);
        const distance =
            (mode === "clasp"
                ? 1.99
                : mode === "coffee"
                  ? 1.53
                  : mode === "wall"
                    ? 4.85
                    : mode === "drawer"
                      ? 2.52
                      : 3.94) *
            Math.max(1, (mode === "bench" ? 1.41 : 1) / camera.aspect) *
            zoom;
        const theta =
            pitch +
            (mode === "clasp"
                ? 0.83
                : mode === "coffee"
                  ? 0.97
                  : mode === "wall"
                    ? 0
                    : mode === "drawer"
                      ? 0.52
                      : 0.263);
        extension = reduced
            ? Number(mode === "clasp")
            : T.MathUtils.lerp(extension, Number(mode === "clasp"), Math.min(1, dt * 6));
        secret.position.z = 0.323 + extension * 0.56;
        // Turn toward the side walls, moving past the equipment at the end of the arc.
        const turn = mode === "bench" ? T.MathUtils.smoothstep(Math.abs(yaw), 0.38, Math.PI / 2) : 0;
        target.lerp(vector(-Math.sign(yaw) * 4.62, 1.48, 0), turn);
        const sideDistance = Math.min(8.5, Math.max(3.74, 6.45 / camera.aspect) * zoom);
        camera.position
            .setFromSphericalCoords(
                T.MathUtils.lerp(distance, sideDistance, turn),
                Math.PI / 2 - theta + turn * 0.036,
                yaw,
            )
            .add(target);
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
        const origin = slots[((outgoing ? previous : current) - 1) % 12].getWorldPosition(vector());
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
        switchLight,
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
