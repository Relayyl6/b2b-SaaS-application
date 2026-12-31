"use client";

import React, { useEffect, useRef } from "react";

const PIECES = [
  { cells: [[1,1,1,1]], color: "#00f0ff" },
  { cells: [[1,0],[1,0],[1,1]], color: "#ff8c00" },
  { cells: [[0,1],[0,1],[1,1]], color: "#5b8cff" },
  { cells: [[1,1],[1,1]], color: "#ffd700" },
  { cells: [[0,1,1],[1,1,0]], color: "#00e676" },
  { cells: [[1,1,1],[0,1,0]], color: "#cc44ff" },
  { cells: [[1,1,0],[0,1,1]], color: "#ff4444" },
];

const CELL = 20;

function rotatePiece(cells: number[][]): number[][] {
  const rows = cells.length;
  const cols = cells[0].length;
  const result: number[][] = Array.from({ length: cols }, () => Array(rows).fill(0));
  for (let r = 0; r < rows; r++) {
    for (let c = 0; c < cols; c++) {
      result[c][rows - 1 - r] = cells[r][c];
    }
  }
  return result;
}

type Piece = { cells: number[][], color: string, x: number, y: number, speed: number, opacity: number };

function spawnPiece(width: number): Piece {
  const template = PIECES[Math.floor(Math.random() * PIECES.length)];
  let cells: number[][] = template.cells.map((r: number[]) => [...r]);
  const rots = Math.floor(Math.random() * 4);
  for (let i = 0; i < rots; i++) cells = rotatePiece(cells);
  const pieceWidth = cells[0].length * CELL;
  const x = Math.random() * Math.max(0, width - pieceWidth);
  return {
    cells,
    color: template.color,
    x,
    y: -cells.length * CELL - Math.random() * 400,
    speed: 1.0 + Math.random() * 1.5,
    opacity: 0.25 + Math.random() * 0.45,
  };
}

export default function TetrisSection() {
  const canvasRef = useRef<HTMLCanvasElement>(null);

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const ctx = canvas.getContext("2d");
    if (!ctx) return;

    let width = canvas.clientWidth;
    let height = canvas.clientHeight;
    canvas.width = width;
    canvas.height = height;

    const count = Math.ceil(width / 80) + 6;
    const pieces: Piece[] = Array.from({ length: count }, () => spawnPiece(width));

    let raf: number;

    const draw = () => {
      ctx.clearRect(0, 0, width, height);
      pieces.forEach((p) => {
        ctx.globalAlpha = p.opacity;
        p.cells.forEach((row, ri) => {
          row.forEach((cell, ci) => {
            if (!cell) return;
            const px = p.x + ci * CELL;
            const py = p.y + ri * CELL;
            ctx.fillStyle = p.color;
            ctx.fillRect(px + 1, py + 1, CELL - 2, CELL - 2);
            ctx.fillStyle = "rgba(255,255,255,0.4)";
            ctx.fillRect(px + 1, py + 1, CELL - 2, 3);
            ctx.fillRect(px + 1, py + 1, 3, CELL - 2);
            ctx.fillStyle = "rgba(0,0,0,0.4)";
            ctx.fillRect(px + 1, py + CELL - 4, CELL - 2, 3);
            ctx.fillRect(px + CELL - 4, py + 1, 3, CELL - 2);
          });
        });
        p.y += p.speed;
        if (p.y > height + 80) {
          const fresh = spawnPiece(width);
          Object.assign(p, fresh);
        }
      });
      ctx.globalAlpha = 1;
      raf = requestAnimationFrame(draw);
    };

    draw();

    const onResize = () => {
      width = canvas.clientWidth;
      height = canvas.clientHeight;
      canvas.width = width;
      canvas.height = height;
    };
    window.addEventListener("resize", onResize);
    return () => {
      cancelAnimationFrame(raf);
      window.removeEventListener("resize", onResize);
    };
  }, []);

  return (
    <div className="relative w-full h-[320px] overflow-hidden pointer-events-none">
      <div className="absolute inset-x-0 top-0 h-2 bg-gradient-to-b from-[#030305] to-transparent z-10" />
      <div className="absolute inset-x-0 bottom-0 h-2 bg-gradient-to-t from-[#030305] to-transparent z-10" />
      <canvas ref={canvasRef} className="absolute inset-0 w-full h-full" />
    </div>
  );
}