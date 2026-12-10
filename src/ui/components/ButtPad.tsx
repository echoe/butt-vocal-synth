import { useRef } from "react";

export type ButtValues = {
  pitch: number;     // Hz, 30..220
  tension: number;   // 0..1
  pressure: number;  // cmH2O, 3..40
  cheeks: number;    // 0..1
  flutter: number;   // 0..1
};

type Props = {
  values: ButtValues;
  onChange: (name: keyof ButtValues, value: number) => void;
  onCommit?: () => void;
};

const W = 200, H = 160;
const clamp = (x: number, lo = 0, hi = 1) => Math.min(hi, Math.max(lo, x));
const q = (x: number) => Math.round(x * 100) / 100;

// Pitch on a log scale, to match the Rust param (log).
const pitchFromY = (y: number) => 30 * Math.pow(220 / 30, 1 - y);
const yFromPitch = (hz: number) => 1 - Math.log(hz / 30) / Math.log(220 / 30);

type Region = "sphincter" | "leftCheek" | "rightCheek" | "crack";

export function ButtPad({ values, onChange, onCommit }: Props) {
  const drag = useRef<{ id: number; region: Region } | null>(null);
  const svg = useRef<SVGSVGElement | null>(null);

  const local = (e: React.PointerEvent) => {
    const r = svg.current!.getBoundingClientRect();
    return { x: clamp((e.clientX - r.left) / r.width), y: clamp((e.clientY - r.top) / r.height) };
  };

  const apply = (region: Region, { x, y }: { x: number; y: number }) => {
    switch (region) {
      case "sphincter":
        // Up/down: pitch. Left/right: tension (left loose, right tight).
        onChange("pitch", q(pitchFromY(y)));
        onChange("tension", q(x));
        break;
      case "leftCheek":
      case "rightCheek":
        // Spread the cheeks apart horizontally to open the oral tube.
        onChange("cheeks", q(region === "leftCheek" ? 1 - x : x));
        break;
      case "crack":
        // Down: more push. Sideways: more flutter.
        onChange("pressure", q(3 + y * 37));
        onChange("flutter", q(x));
        break;
    }
  };

  const down = (region: Region) => (e: React.PointerEvent) => {
    if (e.button !== 0) return;
    (e.currentTarget as Element).setPointerCapture(e.pointerId);
    drag.current = { id: e.pointerId, region };
    apply(region, local(e));
  };
  const move = (e: React.PointerEvent) => {
    if (drag.current?.id === e.pointerId) apply(drag.current.region, local(e));
  };
  const up = () => {
    if (drag.current) onCommit?.();
    drag.current = null;
  };

  // Drawing: a simple butt in profile-ish front view.
  const cheekSpread = 4 + values.cheeks * 14;
  const sphX = 100 + (values.tension - 0.5) * 20;
  const sphY = yFromPitch(values.pitch) * (H - 40) + 20;

  return (
    <svg
      ref={svg}
      viewBox={`0 0 ${W} ${H}`}
      width={W * 2}
      height={H * 2}
      role="group"
      aria-label="Butt control: drag the sphincter, cheeks and crack"
      onPointerMove={move}
      onPointerUp={up}
      onPointerCancel={up}
      onLostPointerCapture={up}
      style={{ touchAction: "none", userSelect: "none" }}
    >
      {/* Body */}
      <path
        d={`M100 20 C40 20 10 70 15 105 C20 140 60 150 100 150 C140 150 180 140 185 105 C190 70 160 20 100 20 Z`}
        fill="#e8a27c"
        stroke="#7a4a33"
        strokeWidth={2}
      />
      {/* Cheeks: left and right draggable hit areas */}
      <ellipse
        cx={70 - cheekSpread / 2} cy={95} rx={38} ry={48}
        fill="#f0b898" stroke="#7a4a33"
        style={{ cursor: "ew-resize" }}
        onPointerDown={down("leftCheek")}
      />
      <ellipse
        cx={130 + cheekSpread / 2} cy={95} rx={38} ry={48}
        fill="#f0b898" stroke="#7a4a33"
        style={{ cursor: "ew-resize" }}
        onPointerDown={down("rightCheek")}
      />
      {/* Crack */}
      <path
        d="M100 30 Q98 90 100 145"
        stroke="#7a4a33" strokeWidth={4} fill="none"
        style={{ cursor: "ns-resize" }}
        onPointerDown={down("crack")}
      />
      {/* Sphincter handle */}
      <circle
        cx={sphX} cy={sphY} r={9}
        fill="#c0504d" stroke="#fff" strokeWidth={2}
        style={{ cursor: "move" }}
        onPointerDown={down("sphincter")}
      />
      <text x={10} y={158} fontSize={9} fill="#333">
        {Math.round(values.pitch)} Hz · push {Math.round(values.pressure)} cmH₂O
      </text>
    </svg>
  );
}

