"use client";
import React, { useEffect, useRef, useState } from "react";
import * as THREE from "three";
import gsap from "gsap";

const SERVICES = [
  // Sell Group
  {
    id: "gateway",
    label: "API GATEWAY",
    color: 0x7c5cff,
    size: 0.1,
    pos: [3.5, 0, 0],
    group: "sell",
    desc: "The front door to the commerce engine. Routes all incoming requests from storefronts, mobile apps, and B2B portals.",
  },
  {
    id: "users",
    label: "USER AUTH",
    color: 0xa996ff,
    size: 0.06,
    pos: [2.8, 0.5, 2.0],
    group: "sell",
    desc: "Stateless JWT validation and tenant isolation. Ensures every request is securely scoped to the correct merchant environment.",
  },
  {
    id: "tenants",
    label: "TENANTS",
    color: 0xa996ff,
    size: 0.06,
    pos: [1.0, -0.2, 3.3],
    group: "sell",
    desc: "Multi-tenant configuration plane. Manages feature flags, API limits, and custom routing per merchant.",
  },
  {
    id: "products",
    label: "CATALOG",
    color: 0xa996ff,
    size: 0.06,
    pos: [-1.0, 0.4, 3.3],
    group: "sell",
    desc: "High-performance read replicas of the product catalog. Optimized for millisecond latency on storefront displays.",
  },

  // Fulfill Group
  {
    id: "orders",
    label: "ORDERS",
    color: 0x5fd58a,
    size: 0.08,
    pos: [-2.8, 0, 2.0],
    group: "fulfill",
    desc: "The central state machine. Transitions orders from pending to fulfilled via event-driven architecture.",
  },
  {
    id: "inventory",
    label: "INVENTORY",
    color: 0x5fd58a,
    size: 0.06,
    pos: [-3.5, -0.5, 0],
    group: "fulfill",
    desc: "Distributed lock manager for stock. Guarantees no overselling across concurrent global checkouts.",
  },
  {
    id: "logistics",
    label: "LOGISTICS",
    color: 0x5fd58a,
    size: 0.06,
    pos: [-2.8, 0.3, -2.0],
    group: "fulfill",
    desc: "Carrier integration layer. Generates labels and subscribes to real-time tracking webhooks.",
  },
  {
    id: "suppliers",
    label: "SUPPLIERS",
    color: 0x5fd58a,
    size: 0.06,
    pos: [-1.0, -0.4, -3.3],
    group: "fulfill",
    desc: "B2B routing for drop-shipping and warehouse replenishment signals.",
  },

  // Get Paid Group
  {
    id: "payments",
    label: "PAYMENTS",
    color: 0xe0b84f,
    size: 0.08,
    pos: [1.0, 0.2, -3.3],
    group: "getpaid",
    desc: "Idempotent payment capture. Interfaces securely with Stripe, Adyen, and regional gateways.",
  },
  {
    id: "analytics",
    label: "ANALYTICS",
    color: 0xe0b84f,
    size: 0.06,
    pos: [2.8, -0.3, -2.0],
    group: "getpaid",
    desc: "Real-time aggregation of GMV, conversion rates, and revenue metrics via OLAP cubes.",
  },
  {
    id: "notifications",
    label: "WEBHOOKS",
    color: 0xe0b84f,
    size: 0.06,
    pos: [3.0, 1.2, -1.5],
    group: "getpaid",
    desc: "Reliable event delivery to merchant systems. Features automatic retries and exponential backoff.",
  },
];

export default function Hero3D() {
  const mountRef = useRef<HTMLDivElement>(null);
  const [reducedMotion, setReducedMotion] = useState(false);
  const [activeService, setActiveService] = useState<string | null>(null);
  const scrollProgressRef = useRef(0);

  useEffect(() => {
    const handleServiceClick = (e: any) => {
      setActiveService(e.detail);
    };

    const handleScroll = () => {
      if (scrollProgressRef.current < 0.15) {
        setActiveService((prev) => {
          if (prev !== null) return null;
          return prev;
        });
      }
    };

    mountRef.current?.addEventListener("serviceClicked", handleServiceClick);
    window.addEventListener("scroll", handleScroll, { passive: true });

    return () => {
      mountRef.current?.removeEventListener(
        "serviceClicked",
        handleServiceClick,
      );
      window.removeEventListener("scroll", handleScroll);
    };
  }, []);

  // Manual scroll listener — drives scrollProgressRef used by the animate() loop
  useEffect(() => {
    const onScroll = () => {
      const wrapper = document.getElementById('globe-wrapper');
      if (!wrapper) return;
      const rect = wrapper.getBoundingClientRect();
      const scrolled = -rect.top; // how much we've scrolled into the wrapper
      const total = rect.height - window.innerHeight; // total scrollable distance
      const progress = Math.max(0, Math.min(1, scrolled / total));
      scrollProgressRef.current = progress;
    };
    window.addEventListener('scroll', onScroll, { passive: true });
    return () => window.removeEventListener('scroll', onScroll);
  }, []);


  useEffect(() => {
    if (window.matchMedia("(prefers-reduced-motion: reduce)").matches) {
      setReducedMotion(true);
      return;
    }

    const container = mountRef.current;
    if (!container) return;

    // SCENE SETUP
    const scene = new THREE.Scene();
    scene.fog = new THREE.FogExp2(0x0a0a0e, 0.02);

    const camera = new THREE.PerspectiveCamera(
      45,
      container.clientWidth / container.clientHeight,
      0.1,
      100,
    );
    camera.position.z = 11;

    const renderer = new THREE.WebGLRenderer({ alpha: true, antialias: true });
    renderer.setPixelRatio(Math.min(window.devicePixelRatio, 2));
    renderer.setSize(container.clientWidth, container.clientHeight);
    container.appendChild(renderer.domElement);

    const scrollGroup = new THREE.Group();
    scene.add(scrollGroup);

    const mainGroup = new THREE.Group();
    scrollGroup.add(mainGroup);

    const rotationGroup = new THREE.Group();
    mainGroup.add(rotationGroup);

    // Initial Side-by-Side State driven by scrollGroup
    scrollGroup.position.x = 3.2;
    scrollGroup.scale.setScalar(0.95); // matches Stage 0 keyframe

    // mainGroup stays at 1; scrollGroup handles all scale transitions
    mainGroup.scale.setScalar(1);

    // ==========================================
    // 0. GALACTIC STARFIELD & COMETS
    // ==========================================
    const starCount = 1500;
    const starGeo = new THREE.BufferGeometry();
    const starPos = new Float32Array(starCount * 3);
    const starColors = new Float32Array(starCount * 3);

    for (let i = 0; i < starCount; i++) {
      const r = 10 + Math.random() * 20;
      const theta = 2 * Math.PI * Math.random();
      const phi = Math.acos(2 * Math.random() - 1);

      starPos[i * 3] = r * Math.sin(phi) * Math.cos(theta);
      starPos[i * 3 + 1] = r * Math.sin(phi) * Math.sin(theta);
      starPos[i * 3 + 2] = r * Math.cos(phi);

      const colorType = Math.random();
      let color;
      if (colorType > 0.9) color = new THREE.Color(0xa996ff);
      else if (colorType > 0.7) color = new THREE.Color(0x7c5cff);
      else if (colorType > 0.4) color = new THREE.Color(0x38bdf8);
      else color = new THREE.Color(0xffffff);

      starColors[i * 3] = color.r;
      starColors[i * 3 + 1] = color.g;
      starColors[i * 3 + 2] = color.b;
    }

    starGeo.setAttribute("position", new THREE.BufferAttribute(starPos, 3));
    starGeo.setAttribute("color", new THREE.BufferAttribute(starColors, 3));

    const starMat = new THREE.PointsMaterial({
      size: 0.05,
      vertexColors: true,
      transparent: true,
      opacity: 0.8,
      sizeAttenuation: true,
    });
    const starMesh = new THREE.Points(starGeo, starMat);
    scene.add(starMesh); // Keep starfield static relative to rotationGroup

    // High-speed Data Comets / Spaceships - REMOVED per user request

    // ==========================================
    // 1. THE WIREFRAME GLOBE
    // ==========================================
    const globeGroup = new THREE.Group();
    rotationGroup.add(globeGroup);

    const GLOBE_RADIUS = 2.6;
    const sphereGeo = new THREE.SphereGeometry(GLOBE_RADIUS, 28, 20);
    const wireGeo = new THREE.WireframeGeometry(sphereGeo);
    const wireMat = new THREE.LineBasicMaterial({
      color: 0x33334a,
      transparent: true,
      opacity: 0.6,
    });
    const wireGlobe = new THREE.LineSegments(wireGeo, wireMat);
    globeGroup.add(wireGlobe);

    const fillMat = new THREE.MeshBasicMaterial({
      color: 0x0a0a0e,
      transparent: false,
    });
    const fillGlobe = new THREE.Mesh(
      new THREE.SphereGeometry(GLOBE_RADIUS * 0.99, 28, 20),
      fillMat,
    );
    globeGroup.add(fillGlobe);

    // ==========================================
    // REAL-LIFE CONTINENT OUTLINES (Shader)
    // ==========================================
    const earthTex = new THREE.TextureLoader().load("/earth-water.png");
    const mapMat = new THREE.ShaderMaterial({
      uniforms: {
        uTexture: { value: earthTex },
        uColor: { value: new THREE.Color(0x4a7fcb) }, // Light blue continent outlines
      },
      vertexShader: `
        varying vec2 vUv;
        void main() {
          vUv = uv;
          gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0);
        }
      `,
      fragmentShader: `
        uniform sampler2D uTexture;
        uniform vec3 uColor;
        varying vec2 vUv;
        void main() {
          vec2 texelSize = vec2(1.0 / 2048.0, 1.0 / 1024.0);
          
          // Sample center and neighbors
          float c = texture2D(uTexture, vUv).r;
          float r = texture2D(uTexture, vUv + vec2(texelSize.x * 2.0, 0.0)).r;
          float t = texture2D(uTexture, vUv + vec2(0.0, texelSize.y * 2.0)).r;
          
          // Simple edge detection (derivative)
          float dx = abs(c - r);
          float dy = abs(c - t);
          float edge = clamp((dx + dy) * 2.0, 0.0, 1.0);
          
          // Faint fill for the landmass itself (since c=1 is ocean, 1-c is land)
          float landFill = (1.0 - c) * 0.05; 
          
          float finalAlpha = max(edge * 0.9, landFill);
          if (finalAlpha < 0.01) discard;
          
          gl_FragColor = vec4(uColor, finalAlpha);
        }
      `,
      transparent: true,
    });
    const mapGlobe = new THREE.Mesh(
      new THREE.SphereGeometry(GLOBE_RADIUS * 1.002, 64, 64),
      mapMat
    );
    // Align texture with our latLongToVector3 coordinates.
    // Our function puts lon 0 (Africa) at x=R. The texture center is lon 0.
    // So we rotate the mapGlobe by -PI/2 on Y so that the texture's u=0.5 faces x=R.
    mapGlobe.rotation.y = -Math.PI / 2;
    globeGroup.add(mapGlobe);

    function latLongToVector3(lat: number, lon: number, radius: number) {
      const phi = (90 - lat) * (Math.PI / 180);
      const theta = (lon + 180) * (Math.PI / 180);
      return new THREE.Vector3(
        -radius * Math.sin(phi) * Math.cos(theta),
        radius * Math.cos(phi),
        radius * Math.sin(phi) * Math.sin(theta),
      );
    }

    const markerDefs = [
      { id: "nyc", lat: 40, lon: -74, group: "sell" },
      { id: "london", lat: 51, lon: 0, group: "sell" },
      { id: "tokyo", lat: 35, lon: 139, group: "sell" },
      { id: "saopaulo", lat: -23, lon: -46, group: "fulfill" },
      { id: "singapore", lat: 1, lon: 103, group: "fulfill" },
      { id: "lagos", lat: 6, lon: 3, group: "fulfill" },
      { id: "berlin", lat: 52, lon: 13, group: "getpaid" },
      { id: "sydney", lat: -33, lon: 151, group: "getpaid" },
    ];
    const groupColors: Record<string, number> = {
      sell: 0x7c5cff,
      fulfill: 0x5fd58a,
      getpaid: 0xe0b84f,
    };

    const markers: {
      id: string;
      mesh: THREE.Mesh;
      group: string;
      pos: THREE.Vector3;
    }[] = [];
    markerDefs.forEach((def) => {
      const pos = latLongToVector3(def.lat, def.lon, GLOBE_RADIUS);
      const mat = new THREE.MeshBasicMaterial({
        color: groupColors[def.group],
        transparent: true,
        opacity: 0.35,
      });
      const mesh = new THREE.Mesh(new THREE.SphereGeometry(0.06, 8, 8), mat);
      mesh.position.copy(pos);
      globeGroup.add(mesh);
      markers.push({ id: def.id, mesh, group: def.group, pos });
    });

    // ==========================================
    // 2. BACKEND SERVICES & LABELS
    // ==========================================
    const servicesGroup = new THREE.Group();
    rotationGroup.add(servicesGroup);

    const serviceMeshMap = new Map<string, { mesh: THREE.Mesh; def: any }>();
    const labelEls: { id: string; el: HTMLDivElement }[] = [];

    SERVICES.forEach((srv) => {
      const geo = new THREE.SphereGeometry(srv.size, 16, 16);
      const mat = new THREE.MeshBasicMaterial({
        color: srv.color,
        transparent: true,
        opacity: 0.8,
      });
      const mesh = new THREE.Mesh(geo, mat);

      const shellGeo = new THREE.IcosahedronGeometry(srv.size * 1.6, 1);
      const shellMat = new THREE.MeshBasicMaterial({
        color: srv.color,
        wireframe: true,
        transparent: true,
        opacity: 0.4,
      });
      const shell = new THREE.Mesh(shellGeo, shellMat);
      mesh.add(shell);

      mesh.position.set(srv.pos[0], srv.pos[1], srv.pos[2]);

      serviceMeshMap.set(srv.id, { mesh, def: srv });
      servicesGroup.add(mesh);

      const el = document.createElement("div");
      el.className =
        "absolute top-0 left-0 text-[9px] font-mono tracking-widest text-white/80 opacity-0 transition-opacity duration-300 pointer-events-auto whitespace-nowrap cursor-pointer hover:text-white z-40 drop-shadow-md";
      el.innerText = srv.label;

      // Dispatch custom event when clicked — only active after scrolling into story zone
      el.addEventListener("pointerdown", (e) => {
        e.stopPropagation(); // prevent drag
        if (scrollProgressRef.current < 0.15) return;
        container.dispatchEvent(
          new CustomEvent("serviceClicked", { detail: srv.id }),
        );
      });

      container.appendChild(el);
      labelEls.push({ id: srv.id, el });
    });

    // ==========================================
    // 3. WORKFLOWS (Packets & Arcs)
    // ==========================================
    const packetGeo = new THREE.SphereGeometry(0.025, 8, 8);
    const lines: { line: THREE.Line; group: string }[] = [];

    const createWorkflow = (
      fromPos: THREE.Vector3,
      toPos: THREE.Vector3,
      color: number,
      workflowGroup: string,
      count: number = 1,
      delayOffset: number = 0,
      speed: number = 1.5,
      arcHeight: number = 1.2,
    ) => {
      const mid = fromPos.clone().add(toPos).multiplyScalar(0.5);
      mid.normalize().multiplyScalar(mid.length() + arcHeight);

      const curve = new THREE.QuadraticBezierCurve3(fromPos, mid, toPos);
      const pathGeo = new THREE.BufferGeometry().setFromPoints(
        curve.getPoints(32),
      );
      const lineMat = new THREE.LineBasicMaterial({
        color,
        transparent: true,
        opacity: 0.15,
      });
      const line = new THREE.Line(pathGeo, lineMat);
      lines.push({ line, group: workflowGroup });
      rotationGroup.add(line);

      for (let i = 0; i < count; i++) {
        const mat = new THREE.MeshBasicMaterial({ color: 0xffffff });
        const mesh = new THREE.Mesh(packetGeo, mat);
        mesh.scale.setScalar(0);
        rotationGroup.add(mesh);

        const proxy = { t: 0 };
        gsap.to(proxy, {
          t: 1,
          duration: speed,
          delay: delayOffset + i * 0.4,
          repeat: -1,
          repeatDelay: Math.random() * 2 + 0.5,
          ease: "power1.inOut",
          onStart: () => {
            mesh.scale.setScalar(1);
          },
          onUpdate: () => {
            const pt = curve.getPoint(proxy.t);
            mesh.position.copy(pt);
          },
        });
      }
    };

    const nyc = markers.find((m) => m.id === "nyc")!.pos;
    const london = markers.find((m) => m.id === "london")!.pos;
    const saopaulo = markers.find((m) => m.id === "saopaulo")!.pos;
    const sydney = markers.find((m) => m.id === "sydney")!.pos;
    const gateway = serviceMeshMap.get("gateway")!.mesh.position;
    const orders = serviceMeshMap.get("orders")!.mesh.position;
    const logistics = serviceMeshMap.get("logistics")!.mesh.position;
    const payments = serviceMeshMap.get("payments")!.mesh.position;
    const products = serviceMeshMap.get("products")!.mesh.position;

    createWorkflow(nyc, gateway, 0x7c5cff, "sell", 2, 0, 1.5, 4);
    createWorkflow(london, gateway, 0x7c5cff, "sell", 1, 1.2, 1.5, 4);
    createWorkflow(gateway, products, 0xa996ff, "sell", 2, 2.0, 1.0, 1);
    createWorkflow(gateway, orders, 0x5fd58a, "fulfill", 2, 1.0, 1.2, 1.5);
    createWorkflow(orders, logistics, 0x5fd58a, "fulfill", 2, 2.5, 1.2, 1.5);
    createWorkflow(logistics, saopaulo, 0x5fd58a, "fulfill", 1, 4.0, 1.5, 4);
    createWorkflow(orders, payments, 0xe0b84f, "getpaid", 2, 0.5, 1.5, 2);
    createWorkflow(
      payments,
      serviceMeshMap.get("analytics")!.mesh.position,
      0xe0b84f,
      "getpaid",
      1,
      2.0,
      1.2,
      1,
    );
    createWorkflow(payments, sydney, 0xe0b84f, "getpaid", 1, 2.5, 1.8, 4);

    // ==========================================
    // 3.5 MOUSE INTERACTIVITY (DRAGGING & CLICKING)
    // ==========================================
    let isDragging = false;
    let previousMousePosition = { x: 0, y: 0 };
    let targetRotationX = 0;
    let targetRotationY = 0;

    const raycaster = new THREE.Raycaster();
    const mouse = new THREE.Vector2();

    const onPointerDown = (e: PointerEvent) => {
      // Raycast to see if we clicked a node
      const rect = container.getBoundingClientRect();
      mouse.x = ((e.clientX - rect.left) / container.clientWidth) * 2 - 1;
      mouse.y = -((e.clientY - rect.top) / container.clientHeight) * 2 + 1;

      raycaster.setFromCamera(mouse, camera);
      const meshes = Array.from(serviceMeshMap.values()).map((v) => v.mesh);
      const intersects = raycaster.intersectObjects(meshes, true);

      if (intersects.length > 0) {
        // Find which service was clicked
        const clickedMesh = intersects[0].object;
        let clickedId = null;
        for (const [id, value] of serviceMeshMap.entries()) {
          // Check if it's the mesh or the shell
          if (value.mesh === clickedMesh || value.mesh === clickedMesh.parent) {
            clickedId = id;
            break;
          }
        }
        if (clickedId && scrollProgressRef.current > 0.15) {
          container.dispatchEvent(
            new CustomEvent("serviceClicked", { detail: clickedId }),
          );
          return; // Skip drag if node clicked
        }
      }

      isDragging = true;
      previousMousePosition = { x: e.clientX, y: e.clientY };
      container.style.cursor = "grabbing";
    };

    const onPointerUp = () => {
      isDragging = false;
      container.style.cursor = "grab";
    };

    const onPointerMove = (e: PointerEvent) => {
      if (isDragging) {
        const deltaX = e.clientX - previousMousePosition.x;
        const deltaY = e.clientY - previousMousePosition.y;

        targetRotationY += deltaX * 0.005;
        targetRotationX += deltaY * 0.005;

        targetRotationX = Math.max(
          -Math.PI / 3,
          Math.min(Math.PI / 3, targetRotationX),
        );
        previousMousePosition = { x: e.clientX, y: e.clientY };
      }
    };

    container.addEventListener("pointerdown", onPointerDown);
    window.addEventListener("pointerup", onPointerUp);
    window.addEventListener("pointermove", onPointerMove);

    // ==========================================
    // 4. GSAP ENTRANCE & PULSE (kept)
    // ==========================================
    let ctx = gsap.context(() => {
      // Intro Entrance Animation
      gsap
        .timeline({ defaults: { ease: "power2.out" } })
        .to(
          ".hero-content > *",
          { opacity: 1, y: 0, duration: 0.8, stagger: 0.15 },
          0.2,
        )
        .to("#scroll-hint", { opacity: 0.6, duration: 0.6 }, 1.0);

      gsap.to(serviceMeshMap.get("gateway")!.mesh.scale, {
        x: 1.2,
        y: 1.2,
        z: 1.2,
        duration: 0.5,
        repeat: -1,
        repeatDelay: 1.2,
        yoyo: true,
        ease: "power1.inOut",
      });
    });

    // Helper: bell-curve easing — returns 0→1→0 across a [start,end] progress range
    function bellCurve(progress: number, start: number, end: number): number {
      if (progress <= start || progress >= end) return 0;
      const p = (progress - start) / (end - start);
      return p < 0.5 ? p * 2 : (1 - p) * 2;
    }

    // ==========================================
    // 5. RENDER LOOP (storytelling driven by scrollProgressRef)
    // ==========================================
    let t = 0;
    let animationFrameId: number;
    const tempV = new THREE.Vector3();

    const animate = () => {
      animationFrameId = requestAnimationFrame(animate);
      t += 0.002;

      const sp = scrollProgressRef.current; // 0 → 1 over the 340vh wrapper

      // --- Globe slide (progress 0 → 0.25) ---
      const slideP = Math.max(0, Math.min(1, sp / 0.25));
      scrollGroup.position.x = 3.2 * (1 - slideP); // slide from 3.2 → 0

      // --- Globe scale: 4 checkpoint stages ---
      // Stage 0 (hero):    0.95  — original starting size
      // Stage 1 (sell):    1.25  — clearly jumps bigger
      // Stage 2 (fulfill): 0.80  — clearly pulls back (very visible dip)
      // Stage 3 (getpaid): 1.0   — settles at final size
      const scaleKeyframes = [
        { t: 0.0,  s: 0.95 },
        { t: 0.3,  s: 1.25 },
        { t: 0.58, s: 0.80 },
        { t: 0.85, s: 1.0  },
        { t: 1.0,  s: 1.0  },
      ];
      let targetScale = 0.95;
      for (let i = 0; i < scaleKeyframes.length - 1; i++) {
        const a = scaleKeyframes[i];
        const b = scaleKeyframes[i + 1];
        if (sp >= a.t && sp <= b.t) {
          const local = (sp - a.t) / (b.t - a.t);
          const eased = local < 0.5 ? 2 * local * local : -1 + (4 - 2 * local) * local;
          targetScale = a.s + (b.s - a.s) * eased;
          break;
        }
      }
      scrollGroup.scale.setScalar(targetScale);

      const intro = document.getElementById("intro-text");
      const hint = document.getElementById("scroll-hint");
      if (intro) intro.style.opacity = Math.max(0, 1 - slideP * 1.5).toFixed(2);
      if (hint) hint.style.opacity = Math.max(0, 0.6 - slideP).toFixed(2);

      // --- Camera zoom (progress 0.1 → 0.8) ---
      const zoomP = Math.max(0, Math.min(1, (sp - 0.1) / 0.7));
      camera.position.z = 11 - zoomP * (11 - 7);
      camera.lookAt(0, 0, 0);

      // --- Storytelling checkpoints (bell curves) ---
      // cp-sell:    0.00 → 0.35
      // cp-fulfill: 0.35 → 0.65
      // cp-getpaid: 0.65 → 1.00
      const checkpoints = [
        { id: "sell",    groupName: "sell",    start: 0.0,  end: 0.35 },
        { id: "fulfill", groupName: "fulfill", start: 0.35, end: 0.65 },
        { id: "getpaid", groupName: "getpaid", start: 0.65, end: 1.0  },
      ] as const;

      checkpoints.forEach(({ id, groupName, start, end }) => {
        const eased = bellCurve(sp, start, end);

        const el = document.getElementById("cp-" + id);
        if (el) el.style.opacity = eased.toFixed(3);

        markers
          .filter((m) => m.group === groupName)
          .forEach((m) => {
            (m.mesh.material as THREE.MeshBasicMaterial).opacity = 0.35 + eased * 0.65;
            m.mesh.scale.setScalar(1 + eased * 1.8);
          });

        Array.from(serviceMeshMap.values())
          .filter((s) => s.def.group === groupName)
          .forEach((s) => {
            (s.mesh.material as THREE.MeshBasicMaterial).opacity = 0.3 + eased * 0.7;
            s.mesh.scale.setScalar(1 + eased * 0.4);
          });

        lines
          .filter((l) => l.group === groupName)
          .forEach((a) => {
            (a.line.material as THREE.LineBasicMaterial).opacity = 0.15 + eased * 0.55;
          });
      });

      // Background starfield rotation
      starMesh.rotation.y += 0.0002;
      starMesh.rotation.x += 0.0001;

      // Handle user interactivity (dragging) & ambient spin
      if (!isDragging) {
        targetRotationY += 0.001; // Constant ambient spin when not dragging
      }

      // Smoothly interpolate rotationGroup towards target rotation (inertia/damping)
      rotationGroup.rotation.y +=
        (targetRotationY - rotationGroup.rotation.y) * 0.1;
      rotationGroup.rotation.x +=
        (targetRotationX - rotationGroup.rotation.x) * 0.1;

      // Gentle float (scrollGroup)
      scrollGroup.position.y = Math.sin(t * 1.5) * 0.05;


      // Update Floating Labels — hidden until user has scrolled into the story zone
      const globeWorldPos = new THREE.Vector3();
      globeGroup.getWorldPosition(globeWorldPos);

      serviceMeshMap.forEach(({ mesh, def }) => {
        tempV.copy(mesh.position);
        tempV.applyMatrix4(rotationGroup.matrixWorld);

        // Check occlusion (is node on front hemisphere?)
        const toNode = tempV.clone().sub(globeWorldPos).normalize();
        const toCamera = camera.position.clone().sub(globeWorldPos).normalize();
        const dot = toNode.dot(toCamera);

        tempV.project(camera);

        const x = (tempV.x * 0.5 + 0.5) * container.clientWidth;
        const y = (tempV.y * -0.5 + 0.5) * container.clientHeight;

        const label = labelEls.find((l) => l.id === def.id);
        if (label && label.el) {
          label.el.style.transform = `translate(-50%, -50%) translate(${x}px, ${y}px)`;
          if (
            scrollProgressRef.current > 0.15 &&
            dot > -0.1 &&
            tempV.z < 1 &&
            tempV.z > -1
          ) {
            label.el.style.opacity = "1";
            label.el.style.pointerEvents = "auto";
          } else {
            label.el.style.opacity = "0";
            label.el.style.pointerEvents = "none";
          }
        }
      });

      renderer.render(scene, camera);
    };

    animate();

    const handleResize = () => {
      camera.aspect = container.clientWidth / container.clientHeight;
      camera.updateProjectionMatrix();
      renderer.setSize(container.clientWidth, container.clientHeight);
    };
    window.addEventListener("resize", handleResize);

    return () => {
      window.removeEventListener("resize", handleResize);
      container.removeEventListener("pointerdown", onPointerDown);
      window.removeEventListener("pointerup", onPointerUp);
      window.removeEventListener("pointermove", onPointerMove);
      cancelAnimationFrame(animationFrameId);
      if (renderer.domElement.parentNode === container) {
        container.removeChild(renderer.domElement);
      }
      labelEls.forEach((l) => {
        if (l.el.parentNode === container) {
          container.removeChild(l.el);
        }
      });
      ctx.revert();
    };
  }, [reducedMotion]);

  return (
    <div
      className="w-full h-full relative bg-transparent overflow-hidden cursor-grab active:cursor-grabbing"
      ref={mountRef}
    >
      {/* HTML OVERLAYS */}
      <div
        id="intro-text"
        className="absolute top-0 left-0 w-full h-full z-10 flex flex-col justify-center pointer-events-none pt-12"
      >
        <div className="w-full max-w-[1200px] mx-auto px-6">
          <div className="hero-content max-w-[540px] flex flex-col items-center text-center">
            {/* Redesigned Announcement Badge */}
            <div className="opacity-0 translate-y-4 inline-flex items-center gap-2 px-1.5 py-1.5 rounded-full border border-white/10 bg-white/[0.03] mb-8 backdrop-blur-md hover:bg-white/[0.05] transition-colors cursor-pointer self-center">
              <span className="flex items-center justify-center bg-[#ffffff] rounded-full px-2.5 py-1 text-[9px] font-bold tracking-[0.15em] text-black uppercase">
                V2.0
              </span>
              <span className="text-[12px] font-medium tracking-wide text-white/70 pr-3">
                The composable backend for modern retail
              </span>
              <svg
                className="w-3 h-3 text-white/40 mr-2 -ml-1"
                fill="none"
                viewBox="0 0 24 24"
                stroke="currentColor"
              >
                <path
                  strokeLinecap="round"
                  strokeLinejoin="round"
                  strokeWidth={2}
                  d="M9 5l7 7-7 7"
                />
              </svg>
            </div>

            {/* Cinematic Headline */}
            <h1 className="opacity-0 translate-y-4 text-[clamp(36px,4.5vw,56px)] font-extrabold leading-[1.05] tracking-tighter mb-6 text-transparent bg-clip-text bg-gradient-to-br from-white via-white to-white/50">
              Sell anywhere.
              <br />
              Ship everywhere.
            </h1>

            {/* Refined Description */}
            <p className="opacity-0 translate-y-4 text-[16px] text-[#8c8c9a] max-w-[440px] leading-[1.6] mb-10 font-medium">
              A headless commerce backend with your own data model, real-time
              fulfillment, and payouts you can actually see coming.
            </p>

            {/* Upgraded Buttons */}
            <div className="opacity-0 translate-y-4 flex items-center justify-center gap-3 pointer-events-auto">
              <button className="group relative px-8 py-4 bg-gradient-to-b from-white to-zinc-300 text-black text-[16px] font-bold rounded-full overflow-hidden transition-all hover:scale-[1.03] active:scale-[0.97] shadow-[0_0_40px_rgba(255,255,255,0.25)] border border-white/10">
                <span className="relative flex items-center gap-2.5 drop-shadow-sm">
                  Start building
                  <svg
                    className="w-5 h-5 transition-transform group-hover:translate-x-1 opacity-90"
                    fill="none"
                    viewBox="0 0 24 24"
                    stroke="currentColor"
                  >
                    <path
                      strokeLinecap="round"
                      strokeLinejoin="round"
                      strokeWidth={2.5}
                      d="M14 5l7 7m0 0l-7 7m7-7H3"
                    />
                  </svg>
                </span>
              </button>
              <button className="px-7 py-4 bg-white/[0.03] hover:bg-white/[0.08] border border-white/[0.1] text-white text-[15px] font-semibold rounded-full transition-all backdrop-blur-md hover:border-white/[0.2]">
                Book a demo
              </button>
            </div>
          </div>
        </div>
      </div>

      {/* SERVICE DETAILS MODAL (GLASSMORPHISM) */}
      <div
        className={`absolute bottom-8 left-8 lg:left-12 z-50 w-[300px] transition-all duration-400 ease-out pointer-events-none ${activeService ? "translate-y-0 opacity-100 scale-100" : "translate-y-8 opacity-0 scale-95"}`}
      >
        <div className="bg-[#0a0a0e]/90 backdrop-blur-2xl border border-white/10 p-6 rounded-2xl shadow-[0_20px_60px_rgba(0,0,0,0.6)] relative pointer-events-auto">
          <button
            className="absolute top-4 right-4 w-6 h-6 flex items-center justify-center rounded-full bg-white/5 hover:bg-white/10 transition-colors text-white/50 text-[10px]"
            onClick={() => setActiveService(null)}
          >
            ✕
          </button>

          {activeService &&
            (() => {
              const svc = SERVICES.find((s) => s.id === activeService)!;
              if (!svc) return null;
              return (
                <>
                  <div
                    className="text-[9px] font-mono tracking-widest text-white/40 mb-3 uppercase"
                    style={{ color: "#" + svc.color.toString(16) }}
                  >
                    {svc.group} GROUP
                  </div>
                  <h3 className="text-xl font-bold text-white mb-3 flex items-center gap-2.5">
                    <div
                      className="w-2.5 h-2.5 rounded-full shadow-[0_0_8px]"
                      style={{
                        backgroundColor: "#" + svc.color.toString(16),
                        boxShadow: `0 0 8px #${svc.color.toString(16)}`,
                      }}
                    ></div>
                    {svc.label}
                  </h3>
                  <p className="text-[#8c8c9a] text-[13px] leading-relaxed mb-5">
                    {svc.desc}
                  </p>
                  <div className="flex justify-between items-center pt-4 border-t border-white/10">
                    <div className="text-[9px] font-mono text-white/30">
                      STATUS
                    </div>
                    <div className="text-[10px] font-mono text-[#5fd58a] flex items-center gap-1.5">
                      <span className="relative flex h-1.5 w-1.5">
                        <span className="animate-ping absolute inline-flex h-full w-full rounded-full bg-[#5fd58a] opacity-75"></span>
                        <span className="relative inline-flex rounded-full h-1.5 w-1.5 bg-[#5fd58a]"></span>
                      </span>
                      ONLINE
                    </div>
                  </div>
                </>
              );
            })()}
        </div>
      </div>

      {/* CHECKPOINTS */}
      <div
        className="checkpoint absolute z-30 opacity-0 pointer-events-none max-w-[300px] text-[13px] leading-[1.6] text-left top-[20%] left-[8%]"
        id="cp-sell"
      >
        <div className="text-[10px] font-bold tracking-[0.08em] mb-1.5 text-[#ffffff]">
          SELL
        </div>
        <div className="text-[18px] font-bold text-white mb-1.5">
          Every dot is a live storefront.
        </div>
        <div className="text-[var(--color-secondary)]">
          Your own product model, deployed anywhere your customers are.
        </div>
      </div>

      <div
        className="checkpoint absolute z-30 opacity-0 pointer-events-none max-w-[300px] text-[13px] leading-[1.6] text-right top-[62%] right-[8%]"
        id="cp-fulfill"
      >
        <div className="text-[10px] font-bold tracking-[0.08em] mb-1.5 text-[#5fd58a]">
          FULFILL
        </div>
        <div className="text-[18px] font-bold text-white mb-1.5">
          Orders move, and you can watch them.
        </div>
        <div className="text-[var(--color-secondary)]">
          Every arc is a real order in flight - reserved, paid, shipped.
        </div>
      </div>

      <div
        className="checkpoint absolute z-30 opacity-0 pointer-events-none max-w-[300px] text-[13px] leading-[1.6] text-right top-[24%] right-[10%]"
        id="cp-getpaid"
      >
        <div className="text-[10px] font-bold tracking-[0.08em] mb-1.5 text-[#e0b84f]">
          GET PAID
        </div>
        <div className="text-[18px] font-bold text-white mb-1.5">
          Money lands the same way - visibly.
        </div>
        <div className="text-[var(--color-secondary)]">
          Pending and settled are never the same color by accident.
        </div>
      </div>

      <div
        id="scroll-hint"
        className="absolute bottom-8 left-1/2 -translate-x-1/2 text-[10px] text-[var(--color-muted)] z-20 tracking-[0.08em] opacity-0 flex flex-col items-center gap-2"
      >
        SCROLL TO EXPLORE
        <div className="w-[1px] h-6 bg-gradient-to-b from-white/30 to-transparent"></div>
      </div>

      {reducedMotion && (
        <div className="absolute bottom-10 left-1/2 -translate-x-1/2 text-[10px] text-[var(--color-muted)] z-20">
          Reduced motion detected - showing a static hero instead of the
          scroll-driven globe.
        </div>
      )}
    </div>
  );
}
