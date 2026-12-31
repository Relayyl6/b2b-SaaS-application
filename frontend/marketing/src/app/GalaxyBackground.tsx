
"use client";

import React, { useEffect, useRef } from "react";


// ─────────────────────────────────────────────────────────────────────────────
//  Helix Nebula  (NGC 7293)  —  "Eye of God"
//  Concentric tilted elliptical rings: cyan → teal → orange-red
//  with a white-blue central star + cross diffraction spike.
// ─────────────────────────────────────────────────────────────────────────────
function drawHelixNebula(
  ctx: CanvasRenderingContext2D,
  cx: number,
  cy: number,
  scale: number
): void {
  ctx.save();

  // ── Coordinate system: translate to centre, apply ~15° tilt ──────────────
  ctx.translate(cx, cy);
  ctx.rotate((15 * Math.PI) / 180);

  const R = scale * 150; // outermost radius reference

  // ── Ring definitions: [rxFactor, ryFactor, color, alpha, lineWidth] ───────
  // Outermost → innermost order so inner rings paint on top.
  const rings: Array<{
    rx: number;
    ry: number;
    color: string;
    alpha: number;
    lw: number;
    blur: number;
  }> = [
    { rx: 1.00, ry: 0.62, color: "210,  80,  20", alpha: 0.22, lw: 28, blur: 18 },
    { rx: 0.88, ry: 0.54, color: "230, 100,  30", alpha: 0.28, lw: 24, blur: 15 },
    { rx: 0.74, ry: 0.46, color: "180, 140,  60", alpha: 0.30, lw: 22, blur: 12 },
    { rx: 0.60, ry: 0.37, color: " 80, 200, 180", alpha: 0.38, lw: 20, blur: 10 },
    { rx: 0.46, ry: 0.28, color: " 40, 220, 210", alpha: 0.50, lw: 18, blur:  8 },
    { rx: 0.30, ry: 0.18, color: "  0, 240, 230", alpha: 0.60, lw: 14, blur:  6 },
  ];

  // ── Draw each ring as a stroked ellipse with glow ────────────────────────
  for (const ring of rings) {
    ctx.save();

    // Glow pass (wide, very faint)
    ctx.globalAlpha = ring.alpha * 0.5;
    ctx.filter = `blur(${ring.blur * 2}px)`;
    ctx.strokeStyle = `rgba(${ring.color}, 1)`;
    ctx.lineWidth = ring.lw * 2;
    ctx.beginPath();
    ctx.ellipse(0, 0, R * ring.rx, R * ring.ry, 0, 0, Math.PI * 2);
    ctx.stroke();

    // Sharp ring pass
    ctx.globalAlpha = ring.alpha;
    ctx.filter = `blur(${ring.blur * 0.5}px)`;
    ctx.lineWidth = ring.lw * 0.5;
    ctx.beginPath();
    ctx.ellipse(0, 0, R * ring.rx, R * ring.ry, 0, 0, Math.PI * 2);
    ctx.stroke();

    ctx.restore();
  }

  // ── Soft nebula fill — radial gradient across the whole disc ──────────────
  {
    ctx.save();
    ctx.scale(1, 0.62); // squash to match ellipse aspect ratio
    const grad = ctx.createRadialGradient(0, 0, 0, 0, 0, R);
    grad.addColorStop(0.00, "rgba(160, 240, 255, 0.08)");
    grad.addColorStop(0.25, "rgba(  0, 200, 190, 0.12)");
    grad.addColorStop(0.50, "rgba(140, 120,  50, 0.10)");
    grad.addColorStop(0.75, "rgba(210,  80,  20, 0.10)");
    grad.addColorStop(1.00, "rgba(  0,   0,   0, 0.00)");
    ctx.globalAlpha = 1;
    ctx.filter = "blur(20px)";
    ctx.fillStyle = grad;
    ctx.beginPath();
    ctx.arc(0, 0, R, 0, Math.PI * 2);
    ctx.fill();
    ctx.restore();
  }

  // ── Central star glow ─────────────────────────────────────────────────────
  {
    ctx.save();
    // Outer halo
    const halo = ctx.createRadialGradient(0, 0, 0, 0, 0, R * 0.12);
    halo.addColorStop(0.0, "rgba(200, 230, 255, 0.90)");
    halo.addColorStop(0.4, "rgba(120, 180, 255, 0.45)");
    halo.addColorStop(1.0, "rgba(  0,  80, 160, 0.00)");
    ctx.filter = "blur(6px)";
    ctx.fillStyle = halo;
    ctx.beginPath();
    ctx.arc(0, 0, R * 0.12, 0, Math.PI * 2);
    ctx.fill();
    ctx.restore();
  }

  // ── Cross-shaped diffraction spikes ───────────────────────────────────────
  {
    ctx.save();
    ctx.globalCompositeOperation = "lighter";

    const spikeLen = R * 0.22;
    const spikeAngles = [0, Math.PI / 2, Math.PI, (3 * Math.PI) / 2];

    for (const angle of spikeAngles) {
      const grad = ctx.createLinearGradient(0, 0, Math.cos(angle) * spikeLen, Math.sin(angle) * spikeLen);
      grad.addColorStop(0.00, "rgba(255, 255, 255, 0.90)");
      grad.addColorStop(0.35, "rgba(180, 220, 255, 0.40)");
      grad.addColorStop(1.00, "rgba(  0,  80, 200, 0.00)");
      ctx.strokeStyle = grad;
      ctx.lineWidth = 1.5;
      ctx.filter = "blur(0.8px)";
      ctx.beginPath();
      ctx.moveTo(0, 0);
      ctx.lineTo(Math.cos(angle) * spikeLen, Math.sin(angle) * spikeLen);
      ctx.stroke();
    }

    // Diagonal secondary spikes (fainter)
    for (const angle of spikeAngles.map((a) => a + Math.PI / 4)) {
      const grad = ctx.createLinearGradient(0, 0, Math.cos(angle) * spikeLen * 0.55, Math.sin(angle) * spikeLen * 0.55);
      grad.addColorStop(0.00, "rgba(255, 255, 255, 0.50)");
      grad.addColorStop(1.00, "rgba(100, 160, 255, 0.00)");
      ctx.strokeStyle = grad;
      ctx.lineWidth = 0.8;
      ctx.beginPath();
      ctx.moveTo(0, 0);
      ctx.lineTo(Math.cos(angle) * spikeLen * 0.55, Math.sin(angle) * spikeLen * 0.55);
      ctx.stroke();
    }

    ctx.restore();
  }

  // ── Stellar point (white hot centre) ─────────────────────────────────────
  {
    ctx.save();
    const star = ctx.createRadialGradient(0, 0, 0, 0, 0, scale * 4);
    star.addColorStop(0.0, "rgba(255, 255, 255, 1.00)");
    star.addColorStop(0.5, "rgba(200, 230, 255, 0.80)");
    star.addColorStop(1.0, "rgba(100, 180, 255, 0.00)");
    ctx.fillStyle = star;
    ctx.beginPath();
    ctx.arc(0, 0, scale * 4, 0, Math.PI * 2);
    ctx.fill();
    ctx.restore();
  }

  ctx.restore(); // un-rotate, un-translate
}


// ─────────────────────────────────────────────────────────────────────────────
//  Cat's Eye Nebula  (NGC 6543)
//  Nested oval stroke shells, cyan-white core, fading to blue-purple.
//  Fine filamentary threads between shells. Bright central knot.
// ─────────────────────────────────────────────────────────────────────────────
function drawCatsEyeNebula(
  ctx: CanvasRenderingContext2D,
  cx: number,
  cy: number,
  scale: number
): void {
  ctx.save();
  ctx.translate(cx, cy);

  const R = scale * 80; // outermost radius reference

  // ── Outer diffuse halo (very faint, large, blurred) ───────────────────────
  {
    ctx.save();
    ctx.scale(1, 0.68);
    const halo = ctx.createRadialGradient(0, 0, R * 0.6, 0, 0, R * 1.15);
    halo.addColorStop(0.0, "rgba( 20,  60, 140, 0.18)");
    halo.addColorStop(0.5, "rgba( 10,  30,  90, 0.10)");
    halo.addColorStop(1.0, "rgba(  0,   0,   0, 0.00)");
    ctx.filter = "blur(18px)";
    ctx.fillStyle = halo;
    ctx.beginPath();
    ctx.arc(0, 0, R * 1.15, 0, Math.PI * 2);
    ctx.fill();
    ctx.restore();
  }

  // ── Concentric oval shells (stroke rings) ─────────────────────────────────
  // Each entry: [rxFactor, ryFactor, strokeColor, alpha, lineWidth, blur]
  const shells: Array<{
    rx: number;
    ry: number;
    r: number; g: number; b: number;
    alpha: number;
    lw: number;
    blur: number;
    rotation: number;
  }> = [
    // Outermost shells — faint blue-purple
    { rx: 1.00, ry: 0.64, r:  50, g:  50, b: 160, alpha: 0.18, lw:  6, blur: 8, rotation:  0 },
    { rx: 0.92, ry: 0.58, r:  60, g:  70, b: 180, alpha: 0.22, lw:  5, blur: 6, rotation:  3 },
    { rx: 0.82, ry: 0.52, r:  70, g:  90, b: 200, alpha: 0.28, lw:  5, blur: 5, rotation: -2 },
    { rx: 0.72, ry: 0.46, r:  60, g: 130, b: 210, alpha: 0.34, lw:  5, blur: 4, rotation:  1 },
    // Mid shells — teal-cyan transition
    { rx: 0.60, ry: 0.38, r:  30, g: 170, b: 220, alpha: 0.40, lw:  6, blur: 4, rotation: -1 },
    { rx: 0.50, ry: 0.32, r:  20, g: 200, b: 230, alpha: 0.48, lw:  6, blur: 3, rotation:  2 },
    { rx: 0.40, ry: 0.26, r:  10, g: 220, b: 240, alpha: 0.55, lw:  5, blur: 3, rotation:  0 },
    // Inner shells — bright cyan-white
    { rx: 0.30, ry: 0.20, r:  40, g: 230, b: 250, alpha: 0.65, lw:  5, blur: 2, rotation: -1 },
    { rx: 0.20, ry: 0.14, r: 120, g: 240, b: 255, alpha: 0.75, lw:  4, blur: 2, rotation:  1 },
    { rx: 0.12, ry: 0.09, r: 200, g: 250, b: 255, alpha: 0.85, lw:  4, blur: 1, rotation:  0 },
  ];

  for (const s of shells) {
    ctx.save();
    ctx.rotate((s.rotation * Math.PI) / 180);

    // Glow pass
    ctx.globalAlpha = s.alpha * 0.6;
    ctx.filter = `blur(${s.blur * 2}px)`;
    ctx.strokeStyle = `rgb(${s.r}, ${s.g}, ${s.b})`;
    ctx.lineWidth = s.lw * 2.5;
    ctx.beginPath();
    ctx.ellipse(0, 0, R * s.rx, R * s.ry, 0, 0, Math.PI * 2);
    ctx.stroke();

    // Sharp ring
    ctx.globalAlpha = s.alpha;
    ctx.filter = `blur(${s.blur * 0.3}px)`;
    ctx.lineWidth = s.lw * 0.6;
    ctx.beginPath();
    ctx.ellipse(0, 0, R * s.rx, R * s.ry, 0, 0, Math.PI * 2);
    ctx.stroke();

    ctx.restore();
  }

  // ── Fine filamentary structure between shells ─────────────────────────────
  {
    ctx.save();
    ctx.globalAlpha = 0.18;
    ctx.filter = "blur(0.6px)";

    // Radial thread count and angular spread
    const threadCount = 18;
    for (let i = 0; i < threadCount; i++) {
      const angle = (i / threadCount) * Math.PI * 2;
      const wobble = (Math.sin(i * 7.3) * 0.06);

      // Thread runs between inner-mid shell and mid-outer shell
      const r0 = R * (0.28 + wobble);
      const r1 = R * (0.72 + wobble * 0.5);
      const x0 = Math.cos(angle) * r0;
      const y0 = Math.sin(angle) * r0 * 0.60; // squash y to oval
      const x1 = Math.cos(angle) * r1;
      const y1 = Math.sin(angle) * r1 * 0.60;

      // Slight lateral curl
      const curlX = Math.cos(angle + Math.PI / 2) * R * 0.05 * Math.sin(i);
      const curlY = Math.sin(angle + Math.PI / 2) * R * 0.05 * Math.sin(i) * 0.60;

      const grad = ctx.createLinearGradient(x0, y0, x1, y1);
      grad.addColorStop(0.0, "rgba( 40, 220, 240, 0.65)");
      grad.addColorStop(0.5, "rgba( 60, 140, 200, 0.35)");
      grad.addColorStop(1.0, "rgba( 50,  60, 160, 0.10)");

      ctx.strokeStyle = grad;
      ctx.lineWidth = 0.6;
      ctx.beginPath();
      ctx.moveTo(x0, y0);
      ctx.quadraticCurveTo(
        (x0 + x1) / 2 + curlX,
        (y0 + y1) / 2 + curlY,
        x1,
        y1
      );
      ctx.stroke();
    }

    ctx.restore();
  }

  // ── Bright inner nebulosity knot ─────────────────────────────────────────
  {
    ctx.save();
    ctx.scale(1, 0.68); // oval shape
    const knot = ctx.createRadialGradient(0, 0, 0, 0, 0, R * 0.10);
    knot.addColorStop(0.00, "rgba(255, 255, 255, 0.70)");
    knot.addColorStop(0.30, "rgba(150, 240, 255, 0.55)");
    knot.addColorStop(0.70, "rgba( 20, 180, 230, 0.25)");
    knot.addColorStop(1.00, "rgba(  0,  80, 160, 0.00)");
    ctx.filter = "blur(3px)";
    ctx.fillStyle = knot;
    ctx.beginPath();
    ctx.arc(0, 0, R * 0.10, 0, Math.PI * 2);
    ctx.fill();
    ctx.restore();
  }

  // ── Central star glow ────────────────────────────────────────────────────
  {
    ctx.save();
    ctx.globalCompositeOperation = "lighter";

    // Diffraction spikes (4 primary)
    const spikeLen = R * 0.18;
    for (let i = 0; i < 4; i++) {
      const angle = (i / 4) * Math.PI;
      for (const dir of [1, -1]) {
        const ex = Math.cos(angle) * spikeLen * dir;
        const ey = Math.sin(angle) * spikeLen * dir;
        const grad = ctx.createLinearGradient(0, 0, ex, ey);
        grad.addColorStop(0.00, "rgba(255, 255, 255, 0.85)");
        grad.addColorStop(0.40, "rgba(180, 240, 255, 0.35)");
        grad.addColorStop(1.00, "rgba( 60, 180, 255, 0.00)");
        ctx.strokeStyle = grad;
        ctx.lineWidth = 1.2;
        ctx.filter = "blur(0.5px)";
        ctx.beginPath();
        ctx.moveTo(0, 0);
        ctx.lineTo(ex, ey);
        ctx.stroke();
      }
    }

    // Hot white pinpoint
    ctx.filter = "none";
    const star = ctx.createRadialGradient(0, 0, 0, 0, 0, scale * 3.5);
    star.addColorStop(0.0, "rgba(255, 255, 255, 1.00)");
    star.addColorStop(0.5, "rgba(200, 240, 255, 0.70)");
    star.addColorStop(1.0, "rgba( 80, 180, 255, 0.00)");
    ctx.fillStyle = star;
    ctx.beginPath();
    ctx.arc(0, 0, scale * 3.5, 0, Math.PI * 2);
    ctx.fill();

    ctx.restore();
  }

  ctx.restore();
}



function drawRingNebula(ctx: CanvasRenderingContext2D, cx: number, cy: number, scale: number): void {
  const outerR = scale * 80;
  const innerR = scale * 44;
  const rx = outerR;
  const ry = outerR * 0.62;
  ctx.save();
  ctx.translate(cx, cy);
  const steps = 48;
  for (let i = 0; i <= steps; i++) {
    const t = i / steps;
    const r = outerR * (1 - t) + innerR * t;
    const yRat = ry / rx;
    let color: string;
    if (t < 0.18) {
      const a = 0.12 + t * 0.45;
      color = 'rgba(210, 100, 30, ' + a + ')';
    } else if (t < 0.42) {
      const p = (t - 0.18) / 0.24;
      color = 'rgba(' + Math.round(150 - p*20) + ',' + Math.round(200 + p*30) + ',' + Math.round(40 + p*60) + ',0.72)';
    } else if (t < 0.72) {
      const p = (t - 0.42) / 0.30;
      color = 'rgba(' + Math.round(30 + p*60) + ',' + Math.round(210 - p*30) + ',' + Math.round(180 + p*60) + ',0.85)';
    } else {
      const p = (t - 0.72) / 0.28;
      color = 'rgba(' + Math.round(90 + p*165) + ',' + Math.round(200 + p*55) + ',' + Math.round(240 + p*15) + ',' + (0.85 + p*0.15) + ')';
    }
    ctx.save();
    ctx.scale(1, yRat);
    ctx.beginPath();
    ctx.arc(0, 0, r, 0, Math.PI * 2);
    ctx.strokeStyle = color;
    ctx.lineWidth = ((outerR - innerR) / steps) * 1.6 / yRat;
    ctx.stroke();
    ctx.restore();
  }
  const yRat2 = ry / rx;
  ctx.save();
  ctx.scale(1, yRat2);
  ctx.beginPath();
  ctx.arc(0, 0, innerR, 0, Math.PI * 2);
  ctx.strokeStyle = 'rgba(200, 240, 255, 0.9)';
  ctx.lineWidth = scale * 1.4 / yRat2;
  ctx.stroke();
  ctx.restore();
  const darkGrad = ctx.createRadialGradient(0, 0, 0, 0, 0, innerR * 0.92);
  darkGrad.addColorStop(0, 'rgba(0, 6, 18, 0.97)');
  darkGrad.addColorStop(0.72, 'rgba(0, 8, 22, 0.88)');
  darkGrad.addColorStop(1, 'rgba(0, 10, 30, 0.00)');
  ctx.save();
  ctx.scale(1, yRat2);
  ctx.beginPath();
  ctx.arc(0, 0, innerR * 0.98, 0, Math.PI * 2);
  ctx.fillStyle = darkGrad;
  ctx.fill();
  ctx.restore();
  const starGrad = ctx.createRadialGradient(0, 0, 0, 0, 0, scale * 5.5);
  starGrad.addColorStop(0, 'rgba(255, 255, 255, 1.00)');
  starGrad.addColorStop(0.3, 'rgba(200, 235, 255, 0.90)');
  starGrad.addColorStop(0.7, 'rgba(140, 200, 255, 0.40)');
  starGrad.addColorStop(1, 'rgba(0, 0, 0, 0.00)');
  ctx.beginPath();
  ctx.arc(0, 0, scale * 5.5, 0, Math.PI * 2);
  ctx.fillStyle = starGrad;
  ctx.fill();
  ctx.beginPath();
  ctx.arc(0, 0, scale * 1.1, 0, Math.PI * 2);
  ctx.fillStyle = '#ffffff';
  ctx.fill();
  ctx.restore();
}

function drawEskimoNebula(ctx: CanvasRenderingContext2D, cx: number, cy: number, scale: number): void {
  const outerR = scale * 70;
  const gapR   = scale * 46;
  const innerR  = scale * 34;
  const SPOKES  = 14;
  ctx.save();
  ctx.translate(cx, cy);
  const outerSteps = 36;
  for (let i = 0; i <= outerSteps; i++) {
    const t = i / outerSteps;
    const r = outerR * (1 - t) + gapR * t;
    let color: string;
    if (t < 0.25) {
      const a = 0.05 + t * 0.25;
      color = 'rgba(200, 80, 20, ' + a + ')';
    } else if (t < 0.60) {
      const p = (t - 0.25) / 0.35;
      color = 'rgba(' + Math.round(200 + p*30) + ',' + Math.round(80 + p*40) + ',' + Math.round(20 - p*10) + ',' + (0.30 + p*0.40) + ')';
    } else {
      const p = (t - 0.60) / 0.40;
      color = 'rgba(235,' + Math.round(130 + p*60) + ',' + Math.round(40 + p*80) + ',' + (0.70 + p*0.25) + ')';
    }
    ctx.beginPath();
    ctx.arc(0, 0, r, 0, Math.PI * 2);
    ctx.strokeStyle = color;
    ctx.lineWidth = ((outerR - gapR) / outerSteps) * 1.55;
    ctx.stroke();
  }
  const gapGrad = ctx.createRadialGradient(0, 0, innerR, 0, 0, gapR);
  gapGrad.addColorStop(0, 'rgba(0, 4, 14, 0.00)');
  gapGrad.addColorStop(0.4, 'rgba(0, 4, 14, 0.85)');
  gapGrad.addColorStop(1, 'rgba(0, 4, 14, 0.96)');
  ctx.beginPath();
  ctx.arc(0, 0, gapR, 0, Math.PI * 2);
  ctx.fillStyle = gapGrad;
  ctx.fill();
  const discGrad = ctx.createRadialGradient(0, 0, 0, 0, 0, innerR);
  discGrad.addColorStop(0, 'rgba(200, 240, 255, 0.95)');
  discGrad.addColorStop(0.3, 'rgba(100, 210, 255, 0.88)');
  discGrad.addColorStop(0.65, 'rgba(30, 170, 230, 0.80)');
  discGrad.addColorStop(0.88, 'rgba(10, 120, 200, 0.70)');
  discGrad.addColorStop(1, 'rgba(0, 80, 160, 0.55)');
  ctx.beginPath();
  ctx.arc(0, 0, innerR, 0, Math.PI * 2);
  ctx.fillStyle = discGrad;
  ctx.fill();
  for (let i = 0; i < SPOKES; i++) {
    const angle = (i / SPOKES) * Math.PI * 2;
    const jitter = (Math.sin(i * 7.3) * 0.12 + Math.cos(i * 3.1) * 0.08);
    const spokeInner = innerR * 0.18;
    const spokeOuter = innerR * (1.0 + jitter * 0.18 + 0.08);
    const cos = Math.cos(angle);
    const sin = Math.sin(angle);
    const spokeGrad = ctx.createLinearGradient(cos*spokeInner, sin*spokeInner, cos*spokeOuter, sin*spokeOuter);
    spokeGrad.addColorStop(0, 'rgba(220, 245, 255, 0.55)');
    spokeGrad.addColorStop(0.45, 'rgba(100, 210, 255, 0.75)');
    spokeGrad.addColorStop(0.80, 'rgba(40, 160, 230, 0.55)');
    spokeGrad.addColorStop(1, 'rgba(0, 90, 180, 0.00)');
    ctx.beginPath();
    ctx.moveTo(cos * spokeInner, sin * spokeInner);
    ctx.lineTo(cos * spokeOuter, sin * spokeOuter);
    ctx.strokeStyle = spokeGrad;
    ctx.lineWidth = scale * (0.9 + Math.abs(jitter) * 1.2);
    ctx.lineCap = 'round';
    ctx.stroke();
  }
  const starGrad = ctx.createRadialGradient(0, 0, 0, 0, 0, scale * 7);
  starGrad.addColorStop(0, 'rgba(255, 255, 255, 1.00)');
  starGrad.addColorStop(0.25, 'rgba(220, 245, 255, 0.92)');
  starGrad.addColorStop(0.60, 'rgba(140, 210, 255, 0.50)');
  starGrad.addColorStop(1, 'rgba(0, 0, 0, 0.00)');
  ctx.beginPath();
  ctx.arc(0, 0, scale * 7, 0, Math.PI * 2);
  ctx.fillStyle = starGrad;
  ctx.fill();
  ctx.beginPath();
  ctx.arc(0, 0, scale * 1.2, 0, Math.PI * 2);
  ctx.fillStyle = '#ffffff';
  ctx.fill();
  ctx.restore();
}



// ── Orion Nebula (M42) ────────────────────────────────────────────────────────
function drawOrionNebula(ctx: CanvasRenderingContext2D, cx: number, cy: number, scale: number) {
  ctx.save();
  ctx.translate(cx, cy);
  // Large background cloud
  const layers = [
    { r: scale*180, color: '200,60,100', a: 0.06, blur: 40 },
    { r: scale*130, color: '220,80,120', a: 0.10, blur: 25 },
    { r: scale*90,  color: '240,110,140', a: 0.14, blur: 18 },
    { r: scale*55,  color: '255,160,180', a: 0.18, blur: 12 },
    { r: scale*28,  color: '255,200,220', a: 0.25, blur:  8 },
    { r: scale*12,  color: '220,240,255', a: 0.70, blur:  4 },
  ];
  layers.forEach(function(l) {
    ctx.save();
    var g = ctx.createRadialGradient(0, 0, 0, 0, 0, l.r);
    g.addColorStop(0, 'rgba(' + l.color + ',' + l.a + ')');
    g.addColorStop(0.5, 'rgba(' + l.color + ',' + (l.a * 0.5) + ')');
    g.addColorStop(1, 'rgba(0,0,0,0)');
    ctx.filter = 'blur(' + l.blur + 'px)';
    ctx.fillStyle = g;
    ctx.beginPath();
    ctx.arc(0, 0, l.r, 0, Math.PI * 2);
    ctx.fill();
    ctx.restore();
  });
  // Wispy filaments
  var filaments = [
    { sx: -60, sy: -80, cpx: -120, cpy: 20, ex: -160, ey: 80 },
    { sx: 70, sy: -90, cpx: 140, cpy: -10, ex: 160, ey: 60 },
    { sx: -20, sy: 100, cpx: 40, cpy: 160, ex: -30, ey: 200 },
    { sx: 50, sy: 80, cpx: 100, cpy: 140, ex: 140, ey: 170 },
  ];
  filaments.forEach(function(f) {
    ctx.save();
    var sf = scale;
    var grad = ctx.createLinearGradient(f.sx*sf, f.sy*sf, f.ex*sf, f.ey*sf);
    grad.addColorStop(0, 'rgba(255,140,180,0.35)');
    grad.addColorStop(0.5, 'rgba(220,100,140,0.20)');
    grad.addColorStop(1, 'rgba(180,60,100,0)');
    ctx.strokeStyle = grad;
    ctx.lineWidth = scale * 8;
    ctx.filter = 'blur(6px)';
    ctx.lineCap = 'round';
    ctx.beginPath();
    ctx.moveTo(f.sx*sf, f.sy*sf);
    ctx.quadraticCurveTo(f.cpx*sf, f.cpy*sf, f.ex*sf, f.ey*sf);
    ctx.stroke();
    ctx.restore();
  });
  // Trapezium bright core stars
  ctx.save();
  ctx.globalCompositeOperation = 'lighter';
  var starPos = [[0,0],[scale*4,scale*3],[scale*-3,scale*5],[scale*2,scale*-4]];
  starPos.forEach(function(p) {
    var sg = ctx.createRadialGradient(p[0],p[1],0,p[0],p[1],scale*8);
    sg.addColorStop(0, 'rgba(200,240,255,0.9)');
    sg.addColorStop(0.3, 'rgba(150,200,255,0.5)');
    sg.addColorStop(1, 'rgba(80,120,255,0)');
    ctx.fillStyle = sg;
    ctx.beginPath();
    ctx.arc(p[0],p[1],scale*8,0,Math.PI*2);
    ctx.fill();
  });
  ctx.restore();
  ctx.restore();
}

// ── Horsehead Nebula (Barnard 33) ────────────────────────────────────────────
function drawHorseheadNebula(ctx: CanvasRenderingContext2D, cx: number, cy: number, scale: number) {
  ctx.save();
  ctx.translate(cx, cy);
  var s = scale;

  // Background H-alpha glow — layered radial fills (NO ctx.filter to avoid bleed)
  var layers = [
    { r: s*130, a: 0.10 },
    { r: s*100, a: 0.18 },
    { r: s*75,  a: 0.22 },
    { r: s*50,  a: 0.18 },
    { r: s*28,  a: 0.12 },
  ];
  layers.forEach(function(l) {
    var g = ctx.createRadialGradient(0, 0, 0, 0, 0, l.r);
    g.addColorStop(0, 'rgba(190,35,45,' + l.a + ')');
    g.addColorStop(0.5, 'rgba(160,22,32,' + (l.a * 0.5) + ')');
    g.addColorStop(1, 'rgba(0,0,0,0)');
    ctx.fillStyle = g;
    ctx.beginPath();
    ctx.arc(0, 0, l.r, 0, Math.PI * 2);
    ctx.fill();
  });

  // Bright emission band — use an arc clip instead of fillRect to avoid horizontal bleed
  ctx.save();
  ctx.beginPath();
  ctx.ellipse(0, s*38, s*90, s*22, 0, 0, Math.PI * 2);
  var bandG = ctx.createRadialGradient(0, s*38, 0, 0, s*38, s*90);
  bandG.addColorStop(0, 'rgba(255,170,140,0.40)');
  bandG.addColorStop(0.5, 'rgba(230,100,100,0.22)');
  bandG.addColorStop(1, 'rgba(0,0,0,0)');
  ctx.fillStyle = bandG;
  ctx.fill();
  ctx.restore();

  // Alnitak star — radial glow only, NO horizontal spikes
  ctx.save();
  ctx.globalCompositeOperation = 'lighter';
  var alnitak = ctx.createRadialGradient(-s*70, -s*80, 0, -s*70, -s*80, s*22);
  alnitak.addColorStop(0, 'rgba(255,255,255,0.95)');
  alnitak.addColorStop(0.15, 'rgba(200,230,255,0.70)');
  alnitak.addColorStop(0.5, 'rgba(120,180,255,0.25)');
  alnitak.addColorStop(1, 'rgba(0,0,0,0)');
  ctx.fillStyle = alnitak;
  ctx.beginPath();
  ctx.arc(-s*70, -s*80, s*22, 0, Math.PI * 2);
  ctx.fill();
  // Diagonal-only diffraction spikes (no horizontal or vertical)
  var diagSpikes = [
    [0.707, -0.707], [-0.707, 0.707],
    [-0.707, -0.707], [0.707, 0.707],
  ];
  diagSpikes.forEach(function(d) {
    var ex = -s*70 + d[0]*s*45;
    var ey = -s*80 + d[1]*s*45;
    var sg = ctx.createLinearGradient(-s*70, -s*80, ex, ey);
    sg.addColorStop(0, 'rgba(255,255,255,0.70)');
    sg.addColorStop(1, 'rgba(160,210,255,0)');
    ctx.strokeStyle = sg;
    ctx.lineWidth = 1.0;
    ctx.lineCap = 'round';
    ctx.beginPath();
    ctx.moveTo(-s*70, -s*80);
    ctx.lineTo(ex, ey);
    ctx.stroke();
  });
  ctx.restore();

  // Dark horsehead silhouette (drawn OVER the red glow)
  ctx.save();
  ctx.beginPath();
  ctx.moveTo(s*10, s*80);
  ctx.lineTo(-s*10, s*80);
  ctx.bezierCurveTo(-s*20, s*60, -s*30, s*30, -s*25, s*5);
  ctx.bezierCurveTo(-s*28, -s*10, -s*20, -s*30, -s*5, -s*40);
  ctx.bezierCurveTo(s*5, -s*50, s*15, -s*55, s*10, -s*65);
  ctx.bezierCurveTo(s*5, -s*72, -s*5, -s*74, -s*12, -s*68);
  ctx.bezierCurveTo(-s*18, -s*62, -s*18, -s*50, -s*15, -s*42);
  ctx.bezierCurveTo(-s*25, -s*38, -s*35, -s*28, -s*30, -s*15);
  ctx.bezierCurveTo(-s*25, s*0, -s*30, s*15, -s*28, s*30);
  ctx.bezierCurveTo(-s*25, s*50, -s*20, s*60, s*10, s*80);
  ctx.closePath();
  var hhgrad = ctx.createRadialGradient(0, s*10, 0, 0, s*10, s*80);
  hhgrad.addColorStop(0, 'rgba(2,2,8,0.98)');
  hhgrad.addColorStop(0.7, 'rgba(4,4,12,0.96)');
  hhgrad.addColorStop(1, 'rgba(8,5,15,0.85)');
  ctx.fillStyle = hhgrad;
  ctx.fill();
  // Ear
  ctx.beginPath();
  ctx.moveTo(-s*12, -s*68);
  ctx.bezierCurveTo(-s*18, -s*80, -s*8, -s*88, s*0, -s*78);
  ctx.bezierCurveTo(-s*2, -s*72, -s*8, -s*70, -s*12, -s*68);
  ctx.fillStyle = 'rgba(2,2,8,0.98)';
  ctx.fill();
  ctx.restore();

  ctx.restore();
}

// ── Tarantula Nebula (30 Doradus) ────────────────────────────────────────────
function drawTarantulaNebula(ctx: CanvasRenderingContext2D, cx: number, cy: number, scale: number) {
  ctx.save();
  ctx.translate(cx, cy);
  var s = scale;
  // Background orange-red cloud
  var bg = ctx.createRadialGradient(0,0,0,0,0,s*160);
  bg.addColorStop(0, 'rgba(220,80,20,0.30)');
  bg.addColorStop(0.4, 'rgba(180,50,10,0.20)');
  bg.addColorStop(0.7, 'rgba(140,30,5,0.10)');
  bg.addColorStop(1, 'rgba(0,0,0,0)');
  ctx.filter = 'blur(20px)';
  ctx.fillStyle = bg;
  ctx.beginPath();
  ctx.arc(0,0,s*160,0,Math.PI*2);
  ctx.fill();
  ctx.filter = 'none';
  // Spider legs (filaments)
  var legs = 9;
  for (var i = 0; i < legs; i++) {
    var angle = (i / legs) * Math.PI * 2 + 0.3;
    var legLen = s * (120 + Math.sin(i * 2.7) * 40);
    var ex = Math.cos(angle) * legLen;
    var ey = Math.sin(angle) * legLen;
    var cpx = Math.cos(angle + 0.3) * legLen * 0.5;
    var cpy = Math.sin(angle + 0.3) * legLen * 0.5;
    var lg = ctx.createLinearGradient(0,0,ex,ey);
    lg.addColorStop(0, 'rgba(255,160,80,0.50)');
    lg.addColorStop(0.4, 'rgba(220,100,40,0.30)');
    lg.addColorStop(1, 'rgba(160,40,10,0)');
    ctx.strokeStyle = lg;
    ctx.lineWidth = s * (6 + Math.sin(i) * 3);
    ctx.lineCap = 'round';
    ctx.filter = 'blur(3px)';
    ctx.beginPath();
    ctx.moveTo(0,0);
    ctx.quadraticCurveTo(cpx,cpy,ex,ey);
    ctx.stroke();
  }
  ctx.filter = 'none';
  // H-II knots
  [[s*60,s*30],[s*-50,s*70],[s*80,s*-40],[s*-70,s*-30],[s*30,s*-80]].forEach(function(p) {
    ctx.save();
    var kg = ctx.createRadialGradient(p[0],p[1],0,p[0],p[1],s*15);
    kg.addColorStop(0, 'rgba(255,200,100,0.6)');
    kg.addColorStop(0.5, 'rgba(220,120,40,0.3)');
    kg.addColorStop(1, 'rgba(0,0,0,0)');
    ctx.filter = 'blur(4px)';
    ctx.fillStyle = kg;
    ctx.beginPath();
    ctx.arc(p[0],p[1],s*15,0,Math.PI*2);
    ctx.fill();
    ctx.restore();
  });
  // R136 central cluster
  ctx.save();
  ctx.globalCompositeOperation = 'lighter';
  var cg = ctx.createRadialGradient(0,0,0,0,0,s*25);
  cg.addColorStop(0,'rgba(255,255,255,0.95)');
  cg.addColorStop(0.2,'rgba(180,220,255,0.7)');
  cg.addColorStop(0.6,'rgba(100,160,255,0.3)');
  cg.addColorStop(1,'rgba(0,0,0,0)');
  ctx.fillStyle = cg;
  ctx.beginPath();
  ctx.arc(0,0,s*25,0,Math.PI*2);
  ctx.fill();
  ctx.restore();
  ctx.restore();
}

// ── Veil Nebula (NGC 6960) ────────────────────────────────────────────────────
function drawVeilNebula(ctx: CanvasRenderingContext2D, cx: number, cy: number, scale: number) {
  ctx.save();
  ctx.translate(cx, cy);
  var s = scale;
  var R = s * 130;
  // Draw as many parallel curved arc strokes — a crescent ribbon
  var strands = 30;
  for (var i = 0; i < strands; i++) {
    var t = i / strands;
    var rOffset = R * (-0.15 + t * 0.30); // spread the strands
    var rBase = R + rOffset;
    // Color: blue-white on inner edge -> magenta on outer
    var red = Math.round(80 + t * 180);
    var grn = Math.round(120 - t * 80);
    var blu = Math.round(255 - t * 80);
    var alpha = 0.06 + Math.sin(t * Math.PI) * 0.12;
    ctx.save();
    var g = ctx.createLinearGradient(-rBase, 0, rBase, 0);
    g.addColorStop(0, 'rgba(' + red + ',' + grn + ',' + blu + ',0)');
    g.addColorStop(0.5, 'rgba(' + red + ',' + grn + ',' + blu + ',' + alpha + ')');
    g.addColorStop(1, 'rgba(' + red + ',' + grn + ',' + blu + ',0)');
    ctx.strokeStyle = g;
    ctx.lineWidth = s * 1.2;
    ctx.lineCap = 'round';
    ctx.beginPath();
    ctx.arc(0, 0, rBase, -Math.PI * 0.7, Math.PI * 0.7);
    ctx.stroke();
    ctx.restore();
  }
  ctx.restore();
}

// ── Crab Nebula (M1) ─────────────────────────────────────────────────────────
function drawCrabNebula(ctx: CanvasRenderingContext2D, cx: number, cy: number, scale: number) {
  ctx.save();
  ctx.translate(cx, cy);
  var s = scale;
  // Oval outer structure
  ctx.save();
  ctx.scale(1, 0.7);
  var shells = [
    { r: s*100, color: '160,30,60', a: 0.12, blur: 20 },
    { r: s*80, color: '120,40,160', a: 0.16, blur: 15 },
    { r: s*60, color: '60,80,200', a: 0.20, blur: 10 },
    { r: s*40, color: '40,160,220', a: 0.28, blur: 7 },
    { r: s*20, color: '160,210,255', a: 0.50, blur: 4 },
  ];
  shells.forEach(function(sh) {
    var g = ctx.createRadialGradient(0,0,0,0,0,sh.r);
    g.addColorStop(0,'rgba(' + sh.color + ',' + sh.a + ')');
    g.addColorStop(0.6,'rgba(' + sh.color + ',' + sh.a * 0.5 + ')');
    g.addColorStop(1,'rgba(0,0,0,0)');
    ctx.filter = 'blur(' + sh.blur + 'px)';
    ctx.fillStyle = g;
    ctx.beginPath();
    ctx.arc(0,0,sh.r,0,Math.PI*2);
    ctx.fill();
  });
  ctx.restore();
  ctx.filter = 'none';
  // Filaments
  for (var i = 0; i < 28; i++) {
    var angle = (i / 28) * Math.PI * 2;
    var jit = Math.sin(i * 3.7) * 0.3;
    var r0 = s * 8;
    var r1 = s * (70 + Math.sin(i * 2.3) * 20);
    var x0 = Math.cos(angle) * r0, y0 = Math.sin(angle) * r0 * 0.7;
    var x1 = Math.cos(angle + jit) * r1, y1 = Math.sin(angle + jit) * r1 * 0.7;
    var cpx = Math.cos(angle + jit * 0.5) * r1 * 0.5 + Math.cos(angle + Math.PI/2) * s * 10;
    var cpy = Math.sin(angle + jit * 0.5) * r1 * 0.5 * 0.7;
    var red = Math.round(60 + Math.sin(i*0.8) * 80);
    var blu = Math.round(180 + Math.cos(i*0.5) * 60);
    var fg = ctx.createLinearGradient(x0,y0,x1,y1);
    fg.addColorStop(0,'rgba(' + red + ',120,' + blu + ',0.5)');
    fg.addColorStop(1,'rgba(' + red + ',60,' + blu + ',0)');
    ctx.strokeStyle = fg;
    ctx.lineWidth = 0.7;
    ctx.beginPath();
    ctx.moveTo(x0,y0);
    ctx.quadraticCurveTo(cpx,cpy,x1,y1);
    ctx.stroke();
  }
  // Pulsar
  ctx.save();
  ctx.globalCompositeOperation = 'lighter';
  var pg = ctx.createRadialGradient(0,0,0,0,0,s*10);
  pg.addColorStop(0,'rgba(255,255,255,0.9)');
  pg.addColorStop(0.4,'rgba(160,220,255,0.5)');
  pg.addColorStop(1,'rgba(0,0,0,0)');
  ctx.fillStyle = pg;
  ctx.beginPath();
  ctx.arc(0,0,s*10,0,Math.PI*2);
  ctx.fill();
  ctx.restore();
  ctx.restore();
}

// ── Pillars of Creation (Eagle Nebula M16) ────────────────────────────────────
function drawPillarsNebula(ctx: CanvasRenderingContext2D, cx: number, cy: number, scale: number) {
  ctx.save();
  ctx.translate(cx, cy);
  var s = scale;
  // Background teal-green cloud
  var bg = ctx.createRadialGradient(0, s*60, 0, 0, s*60, s*200);
  bg.addColorStop(0, 'rgba(40,180,140,0.28)');
  bg.addColorStop(0.4, 'rgba(20,140,100,0.18)');
  bg.addColorStop(0.8, 'rgba(10,80,60,0.10)');
  bg.addColorStop(1, 'rgba(0,0,0,0)');
  ctx.filter = 'blur(18px)';
  ctx.fillStyle = bg;
  ctx.beginPath();
  ctx.ellipse(0, s*60, s*140, s*180, 0, 0, Math.PI*2);
  ctx.fill();
  ctx.filter = 'none';
  // Three pillars
  var pillars = [
    { x: 0,    topW: s*14, botW: s*30, height: s*200, lean: s*5,  color: '20,15,8' },
    { x: s*55, topW: s*10, botW: s*22, height: s*145, lean: -s*3, color: '15,12,6' },
    { x:-s*48, topW: s*8,  botW: s*18, height: s*165, lean: s*8,  color: '18,13,7' },
  ];
  pillars.forEach(function(p) {
    ctx.save();
    ctx.translate(p.x + p.lean, 0);
    // Pillar body (dark)
    ctx.beginPath();
    ctx.moveTo(-p.topW, -p.height);
    ctx.bezierCurveTo(-p.topW*1.1, -p.height*0.7, -p.botW*0.9, -p.height*0.3, -p.botW, 0);
    ctx.lineTo(p.botW, 0);
    ctx.bezierCurveTo(p.botW*0.9, -p.height*0.3, p.topW*1.1, -p.height*0.7, p.topW, -p.height);
    ctx.closePath();
    ctx.fillStyle = 'rgba(' + p.color + ',0.97)';
    ctx.fill();
    // Illuminated left rim glow
    var rimGrad = ctx.createLinearGradient(-p.topW, 0, -p.topW - s*12, 0);
    rimGrad.addColorStop(0, 'rgba(200,180,80,0.50)');
    rimGrad.addColorStop(0.5, 'rgba(80,200,160,0.25)');
    rimGrad.addColorStop(1, 'rgba(0,0,0,0)');
    ctx.strokeStyle = rimGrad;
    ctx.lineWidth = s * 4;
    ctx.filter = 'blur(3px)';
    ctx.beginPath();
    ctx.moveTo(-p.topW, -p.height);
    ctx.bezierCurveTo(-p.topW*1.1, -p.height*0.7, -p.botW*0.9, -p.height*0.3, -p.botW, 0);
    ctx.stroke();
    ctx.filter = 'none';
    // Hot star-forming tips
    ctx.save();
    ctx.globalCompositeOperation = 'lighter';
    var tipG = ctx.createRadialGradient(0, -p.height, 0, 0, -p.height, s*18);
    tipG.addColorStop(0, 'rgba(255,220,120,0.70)');
    tipG.addColorStop(0.4, 'rgba(180,255,180,0.30)');
    tipG.addColorStop(1, 'rgba(0,0,0,0)');
    ctx.fillStyle = tipG;
    ctx.beginPath();
    ctx.arc(0, -p.height, s*18, 0, Math.PI*2);
    ctx.fill();
    ctx.restore();
    ctx.restore();
  });
  ctx.restore();
}

// ── Lagoon Nebula (M8) ────────────────────────────────────────────────────────
function drawLagoonNebula(ctx: CanvasRenderingContext2D, cx: number, cy: number, scale: number) {
  ctx.save();
  ctx.translate(cx, cy);
  var s = scale;
  // Left lobe (brighter, more magenta)
  var leftG = ctx.createRadialGradient(-s*50, 0, 0, -s*50, 0, s*120);
  leftG.addColorStop(0, 'rgba(240,120,180,0.35)');
  leftG.addColorStop(0.4, 'rgba(200,80,140,0.20)');
  leftG.addColorStop(0.8, 'rgba(160,40,100,0.10)');
  leftG.addColorStop(1, 'rgba(0,0,0,0)');
  ctx.filter = 'blur(14px)';
  ctx.fillStyle = leftG;
  ctx.beginPath();
  ctx.arc(-s*50, 0, s*120, 0, Math.PI*2);
  ctx.fill();
  // Right lobe (softer, more rosy)
  var rightG = ctx.createRadialGradient(s*50, s*10, 0, s*50, s*10, s*100);
  rightG.addColorStop(0, 'rgba(220,100,140,0.30)');
  rightG.addColorStop(0.5, 'rgba(180,60,100,0.18)');
  rightG.addColorStop(1, 'rgba(0,0,0,0)');
  ctx.fillStyle = rightG;
  ctx.beginPath();
  ctx.arc(s*50, s*10, s*100, 0, Math.PI*2);
  ctx.fill();
  ctx.filter = 'none';
  // Dark lagoon lane
  ctx.save();
  ctx.beginPath();
  ctx.moveTo(-s*100, -s*15);
  ctx.bezierCurveTo(-s*40, s*25, s*20, -s*25, s*100, s*5);
  ctx.bezierCurveTo(s*60, s*40, -s*20, s*50, -s*100, s*25);
  ctx.closePath();
  var laneG = ctx.createLinearGradient(0,-s*15,0,s*40);
  laneG.addColorStop(0, 'rgba(2,2,6,0.75)');
  laneG.addColorStop(0.5, 'rgba(4,3,8,0.60)');
  laneG.addColorStop(1, 'rgba(0,0,0,0)');
  ctx.fillStyle = laneG;
  ctx.fill();
  ctx.restore();
  // Star cluster
  [[0,-s*20],[s*20,s*10],[-s*15,s*5],[s*40,-s*30],[-s*35,-s*35]].forEach(function(p) {
    var sg = ctx.createRadialGradient(p[0],p[1],0,p[0],p[1],s*5);
    sg.addColorStop(0,'rgba(255,255,255,0.8)');
    sg.addColorStop(1,'rgba(255,200,220,0)');
    ctx.fillStyle = sg;
    ctx.beginPath();
    ctx.arc(p[0],p[1],s*5,0,Math.PI*2);
    ctx.fill();
  });
  ctx.restore();
}


export default function GalaxyBackground() {
  const canvasRef = useRef<HTMLCanvasElement>(null);

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const ctx = canvas.getContext("2d") as CanvasRenderingContext2D;
    if (!ctx) return;

    let width = window.innerWidth;
    let height = window.innerHeight;
    canvas.width = width;
    canvas.height = height;

    const stars: { x: number; y: number; size: number; speed: number; brightness: number; pulsing: boolean; pulseSpeed: number; phase: number }[] = [];

    for (let i = 0; i < 400; i++) {
      stars.push({
        x: Math.random() * width, y: Math.random() * height,
        size: Math.random() * 1.5 + 0.1, speed: Math.random() * 0.05,
        brightness: Math.random(), pulsing: Math.random() > 0.5,
        pulseSpeed: Math.random() * 0.02 + 0.005, phase: Math.random() * Math.PI * 2,
      });
    }

    // Diagonal shooting stars — move top-right to bottom-left at 45°
    type ShootingStar = { x: number; y: number; len: number; speed: number; opacity: number; delay: number };
    const shootingStars: ShootingStar[] = [];
    const resetShootingStar = (s: ShootingStar) => {
      s.x = width * 0.4 + Math.random() * width * 0.8;
      s.y = -60 - Math.random() * 200;
      s.len = 60 + Math.random() * 80;
      s.speed = 6 + Math.random() * 5;
      s.opacity = 0;
      s.delay = Math.random() * 300;
    };
    for (let i = 0; i < 5; i++) {
      const s: ShootingStar = { x: 0, y: 0, len: 0, speed: 0, opacity: 0, delay: 0 };
      resetShootingStar(s);
      s.delay = Math.random() * 500; // stagger initial spawns
      shootingStars.push(s);
    }

    let animationFrameId: number;

    const render = () => {
      ctx.clearRect(0, 0, width, height);
      // ── Draw nebulas (6 kept for performance) ────────────────────────────
      drawHorseheadNebula(ctx, width * 0.90, height * 0.85, 0.65);

      ctx.filter = "none";
      ctx.globalAlpha = 1;
      ctx.globalCompositeOperation = "source-over";

      // ── Stars ─────────────────────────────────────────────────────────────
      stars.forEach((star) => {
        let alpha = star.brightness;
        if (star.pulsing) {
          alpha = star.brightness * (0.5 + 0.5 * Math.sin(star.phase));
          star.phase += star.pulseSpeed;
        }
        ctx.beginPath();
        ctx.arc(star.x, star.y, star.size, 0, Math.PI * 2);
        ctx.fillStyle = star.size > 1.2 ? "rgba(200, 220, 255, " + alpha + ")" : "rgba(255, 255, 255, " + alpha + ")";
        ctx.fill();
        star.y -= star.speed;
        if (star.y < 0) star.y = height;
      });

      // ── Diagonal shooting stars (top-right → bottom-left, 45°) ───────────
      shootingStars.forEach((s) => {
        if (s.delay > 0) { s.delay--; return; }
        s.x -= s.speed;
        s.y += s.speed;
        s.opacity = Math.min(0.9, s.opacity + 0.08);
        // Trail points back along the diagonal (upper-right of current pos)
        const tx = s.x + s.len;
        const ty = s.y - s.len;
        const grad = ctx.createLinearGradient(s.x, s.y, tx, ty);
        grad.addColorStop(0, "rgba(255,255,255," + s.opacity + ")");
        grad.addColorStop(0.4, "rgba(200,230,255," + (s.opacity * 0.4) + ")");
        grad.addColorStop(1, "rgba(180,210,255,0)");
        ctx.beginPath();
        ctx.strokeStyle = grad;
        ctx.lineWidth = 1.2;
        ctx.lineCap = "round";
        ctx.moveTo(s.x, s.y);
        ctx.lineTo(tx, ty);
        ctx.stroke();
        if (s.x < -s.len || s.y > height + s.len) resetShootingStar(s);
      });

      animationFrameId = requestAnimationFrame(render);

    };

    render();

    const handleResize = () => {
      width = window.innerWidth;
      height = window.innerHeight;
      canvas.width = width;
      canvas.height = height;
    };
    window.addEventListener("resize", handleResize);

    return () => {
      cancelAnimationFrame(animationFrameId);
      window.removeEventListener("resize", handleResize);
    };
  }, []);

  return (
    <div className="fixed inset-0 z-[-1] pointer-events-none overflow-hidden bg-[#030305]">
      <div className="absolute inset-0 bg-[radial-gradient(ellipse_at_50%_0%,_rgba(15,20,35,1)_0%,_rgba(3,3,5,1)_100%)]" />
      <canvas ref={canvasRef} className="absolute inset-0 w-full h-full opacity-95" />
    </div>
  );
}
