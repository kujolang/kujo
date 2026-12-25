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
    function imageMap(img) {
        let t = new T.Texture(img);
        t.colorSpace = T.SRGBColorSpace;
        t.needsUpdate = true;
        t.anisotropy = 4;
        return t;
    }
    function printed(id, w, h) {
        const canvas = document.createElement("canvas");
        canvas.width = w;
        canvas.height = h;
        const c = canvas.getContext("2d");
        const pixels = engine.pixels(id, w, h);
        if (pixels) c.putImageData(new ImageData(pixels, w, h), 0, 0);
        else
            for (const [kind, color, alpha, x, y, width, height, angle, text] of engine.inscription(
                id,
            )) {
                c.setTransform(1, 0, 0, 1, x, y);
                c.rotate(angle);
                c.globalAlpha = alpha;
                c.fillStyle = "#" + color.toString(16).padStart(6, "0");
                if (!kind) c.fillRect(0, 0, width, height);
                else {
                    c.font = height + "px " + (kind === 2 ? "Caveat" : "'Departure Mono'");
                    c.textAlign = kind === 3 ? "center" : "left";
                    c.fillText(text, 0, 0, width);
                }
            }
        return imageMap(canvas);
    }
    const materials = [],
        banded = [];
    function resolve(id) {
        if (!id || materials[id]) return materials[id];
        const [color, metal, rough, opacity, basic, bands, w, h, fog] = engine.surfaces.subarray(
            id * 9,
            id * 9 + 9,
        );
        const m = basic ? new T.MeshBasicMaterial({ color }) : mat(color, metal, rough);
        m.fog = !!fog;
        if (bands) banded.push(m);
        if (opacity < 1 || id === 33 || id === 34 || id === 55)
            Object.assign(m, { transparent: true, opacity, depthWrite: false });
        if (w) m.map = printed(id, w, h);
        else if (id === 35) m.map = imageMap(bay);
        else if (id >= 56 && id < 62) m.map = imageMap(slides[id - 56]);
        else if (id >= 64) m.map = imageMap(gallery[Math.floor((id - 64) / 4)].photos[id % 4].image);
        return (materials[id] = m);
    }
    const nodes = [scene],
        handles = [],
        model = engine.model();

    for (let i = 16; i < model.length; i += 16) {
        const [shape, parent, material, x, y, z, w, h, d, r, rx, ry, rz, action, handle, shadow] =
            model.subarray(i, i + 16);
        const p = nodes[parent],
            m = resolve(material);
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
                obj = mesh(p, new T.SphereGeometry(r, 28, 16), m, x, y, z);
                obj.scale.set(w, h, d);
                break;
            case 5:
                obj = face(p, m, x, y, z, w, h);
                break;
            case 6: {
                const curve = new T.QuadraticBezierCurve3(
                    vector(w, h, 0),
                    vector(rx, ry, 0),
                    vector(d, r, 0),
                );
                obj = mesh(p, new T.TubeGeometry(curve, 8, rz, 5, false), m, x, y, z);
                break;
            }
            case 7:
                obj = add(p, new T.PointLight(w, h, d), x, y, z);
                break;
            case 8:
                obj = add(p, new T.HemisphereLight(w, d, h), x, y, z);
                break;
            case 9:
                obj = add(p, new T.DirectionalLight(w, h), x, y, z);
                break;
            case 10: {
                const glow = new T.SpriteMaterial({
                    map: m.map,
                    transparent: true,
                    blending: T.AdditiveBlending,
                    depthWrite: false,
                });
                obj = add(p, new T.Sprite(glow), x, y, z);
                break;
            }
            default:
                throw Error("Unknown scene primitive");
        }
        nodes.push(obj);
        if (shape !== 6) obj.rotation.set(rx, ry, rz);
        if (handle) handles[handle] = obj;
        obj.userData.action = action;
        if (shadow && m?.isMeshStandardMaterial && !m.transparent)
            obj.castShadow = obj.receiveShadow = true;
    }
    // Venetian light in world space, shared across furniture and architecture.
    for (let m of banded) {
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

    const [top, wall, chart, strings, screen, oldCard, card, ambient, sun, fill, bulb] =
        handles.slice(18);
    top.receiveShadow = true;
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
    const solid = mat(0x087774),
        dash = new T.LineDashedMaterial({ color: 0xbb3910, dashSize: 0.035, gapSize: 0.025 });
    const strand = new T.CylinderGeometry(0.003, 0.003, 1, 8);
    function threads(lines) {
        for (const line of strings.children) if (line.geometry !== strand) line.geometry.dispose();
        strings.clear();
        for (const line of lines) {
            const [x, y, a, b] = engine.thread(line);
            if (line[4]) {
                const points = [vector(x, y, 0.001), vector(a, b, 0.001)];
                const g = new T.BufferGeometry().setFromPoints(points);
                strings.add(new T.Line(g, dash).computeLineDistances());
            } else {
                const cord = mesh(strings, strand, solid, x, y, 0.001);
                cord.scale.y = a;
                cord.rotation.z = b;
            }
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
        materials[35].color.set(state[16]);
        sun.intensity = state[11];
        fill.color.set(state[17]);
        fill.intensity = state[12];
        bulb.color.set(state[18]);
        bulb.intensity = state[13];
        scene.environmentIntensity = state[14];
        ambient.intensity = state[15];
        return night;
    }
    switchLight();
    let mode = "bench";
    function view(name) {
        mode = name;
        sun.shadow.needsUpdate = true;
        engine.station(name);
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
            while (o && !o.userData.action) o = o.parent;
            if (o && o.visible && mode !== "wall") return o.userData.action;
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
        camera.clearViewOffset();
        if (state[420]) camera.setViewOffset(w, h, 0, h * state[420], w, h);
        mirror.visible = !!state[311];
        handles.forEach((obj, i) => {
            const k = 64 + i * 8;
            obj.position.fromArray(state, k);
            obj.rotation.set(state[k + 3], state[k + 4], state[k + 5]);
            obj.scale.setScalar(state[k + 6]);
            obj.visible = !!state[k + 7];
        });
        renderer.render(scene, camera);
        return state[23] > 0;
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
