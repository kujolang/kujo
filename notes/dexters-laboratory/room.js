import { Reflector } from "three/addons/objects/Reflector.js";
import * as T from "three";
import { RoundedBoxGeometry } from "three/addons/geometries/RoundedBoxGeometry.js";
import { RoomEnvironment } from "three/addons/environments/RoomEnvironment.js";

export function makeRoom(canvas, bay, images, engine, slides, gallery) {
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

    // The Blood scene graph supplies parents, geometry, transforms, pick
    // actions and animation handles. Only materials and GPU objects live here.
    const materials = [
        null,
        steel,
        black,
        rubber,
        cream,
        teal,
        dark,
        gold,
        wood,
        glass,
        white,
        walnut,
        edge,
        slideGlass,
        new T.MeshBasicMaterial({ transparent: true, opacity: 0, depthWrite: false }),
        mat(0x82000c, 0.14, 0.14),
        mat(0xe10a21, 0.16, 0.29),
        flat(0xbfff83),
        mat(0x402112),
        mat(0xc6803d),
        mat(0x562315, 0.15, 0.2),
        mat(0x780307, 0.19, 0.1),
        mat(0x7e0715, 0.2, 0.12),
    ];
    const nodes = [scene],
        handles = [],
        model = engine.model();
    const actions = [
        "",
        "inspect",
        "drawer",
        "clasp",
        "lens",
        "wall",
        "report",
        "sheet",
        "spill",
        "lamp",
        "coffee",
    ];
    for (let i = 16; i < model.length; i += 16) {
        const [shape, parent, material, x, y, z, w, h, d, r, rx, ry, rz, action, handle, index] =
            model.subarray(i, i + 16);
        const p = nodes[parent],
            m = materials[material];
        let obj;
        switch (shape) {
            case 0:
                obj = group(p, x, y, z);
                break;
            case 1:
                obj = box(p, m, x, y, z, w, h, d, r);
                break;
            case 2:
                obj = cyl(p, m, x, y, z, w, h, d);
                break;
            case 3:
                obj = mesh(p, new T.TorusGeometry(w, h, d, r), m, x, y, z);
                break;
            case 4:
                if (material === 21) {
                    obj = mesh(p, new T.SphereGeometry(0.039, 28, 16), m, x, y, z);
                    obj.scale.set(0.8 + index * 0.028, 0.23, 1.07);
                    table(
                        p,
                        new T.MeshBasicMaterial({ map: imageMap(slides[index]) }),
                        x,
                        0.066,
                        -0.145,
                        0.043,
                        0.043,
                    );
                } else {
                    obj = mesh(p, new T.SphereGeometry(0.045, 20, 14), m, x, y, z);
                    obj.scale.set(0.24, 1, 1.2);
                }
                break;
            default:
                throw Error("Unknown scene primitive");
        }
        nodes.push(obj);
        obj.rotation.set(rx, ry, rz);
        if (handle) handles[handle] = obj;
        obj.name = action >= 32 ? "slide" + (action - 31) : actions[action];
    }
    const [
        ,
        windows,
        stage,
        carrier,
        rack,
        lid,
        secret,
        scope,
        crt,
        keyboard,
        sheet,
        vial,
        printer,
        paper,
        lamp,
        rotor,
        cup,
        breakfast,
    ] = handles;
    breakfast.visible = false;
    const slots = handles.slice(32, 44);
    slots.forEach((piece, i) =>
        print(
            piece,
            String(i + 1).padStart(2, "0"),
            0,
            0.058,
            0.245,
            0.056,
            0.027,
            "#f5dfba",
            "#1f1a12",
        ),
    );
    // Window wall and corridor
    const sky = new T.MeshBasicMaterial({ map: imageMap(bay), fog: false });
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
    add(scene, new T.PointLight(0xffe5af, 4.4, 5), 0, 1.9, -6.29);
    print(scene, "TRACE LAB   /   03", -0.16, 1.35, -4.87, 0.79, 0.15);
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

    contact(0, 0.25, 2.8, 2.3);
    const oldCard = table(carrier, flat(0xffffff), 0, 0.006, 0, 1.12, 1.12);
    const card = table(carrier, flat(0xffffff), 0, 0.006, 0, 1.12, 1.12);
    contact(-1.21, -0.8, 1.68, 1.2);
    contact(-1.85, 0.08, 1.53, 1.68);
    contact(1.88, -0.18, 2.19, 1.74);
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
    print(crt, "OPTIC    240", -0.444, 0.288, 0.436, 0.346, 0.068, "#625848");
    contact(2.32, 0.78, 2, 0.88);
    // A folded printout at the near edge of the desk.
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
    table(sheet, new T.MeshBasicMaterial({ map: letter }), 0, 0.006, 0, 0.46, 0.63);
    const bulb = add(lamp, new T.PointLight(0xffba60, 0.75, 2), -0.32, 0.88, 0);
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
    const state = engine.state;
    function switchLight() {
        const night = engine.light();
        flare.visible = !night;
        sky.color.set(state[16]);
        sun.intensity = state[11];
        fill.color.set(state[17]);
        fill.intensity = state[12];
        bulb.color.set(state[18]);
        bulb.intensity = state[13];
        scene.environmentIntensity = state[14];
        scene.children.find((o) => o.isHemisphereLight).intensity = state[15];
        return night;
    }
    switchLight();
    let mode = "bench";
    function view(name) {
        mode = name;
        sun.shadow.needsUpdate = true;
        cup.visible = name !== "clasp";
        mirror.visible = name === "bench" || name === "drawer";
        breakfast.visible = name === "coffee";
        engine.station(name);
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
        const w = canvas.clientWidth,
            h = canvas.clientHeight;
        if (!w || !h) return;
        const ratio = Math.min(devicePixelRatio, 1.6, Math.sqrt(2100000 / (w * h)));
        if (canvas.width !== Math.floor(w * ratio) || canvas.height !== Math.floor(h * ratio))
            renderer.setSize(w * ratio, h * ratio, false);
        camera.aspect = w / h;
        camera.updateProjectionMatrix();
        const current = state[20];
        engine.frame(now, camera.aspect, id, reduced);
        if (current && id !== current) {
            oldCard.material.map?.dispose();
            oldCard.material.map = imageMap(slides[current - 1]);
            oldCard.material.needsUpdate = true;
        }
        camera.position.fromArray(state, 7);
        camera.lookAt(vector().fromArray(state, 4));
        rotor.rotation.z = state[32];
        secret.position.z = state[33];
        camera.clearViewOffset();
        if (mode === "wall") camera.setViewOffset(w, h, 0, h * 0.055, w, h);
        lid.rotation.x = state[34];
        slots.forEach((s, i) => {
            s.visible = i + 1 !== id;
            s.position.y = state[36 + i];
            s.rotation.z = state[48 + i];
        });
        const transfer = state[23];
        const origin = slots[state[28]].getWorldPosition(vector());
        carrier.position.lerpVectors(origin, vector(0, 0.104, 0.23), state[24]);
        carrier.position.y += state[25];
        carrier.scale.setScalar(state[26]);
        carrier.rotation.z = state[27];
        card.visible = transfer <= 0.5;
        oldCard.visible = !card.visible;
        paper.position.z = state[35];
        renderer.render(scene, camera);
        return transfer > 0;
    }
    return {
        switchLight,
        view,
        orbit: engine.orbit,
        pick,
        render,
        threads,
        refresh() {
            tex.needsUpdate = true;
            monitor.needsUpdate = true;
        },
        print() {
            engine.print(performance.now());
        },
    };
}
