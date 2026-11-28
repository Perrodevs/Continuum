import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { motion, useReducedMotion } from "motion/react";
import Konva from "konva/lib/Core";
import { Arrow } from "konva/lib/shapes/Arrow";
import { Rect } from "konva/lib/shapes/Rect";
import { Text } from "konva/lib/shapes/Text";
import Proton, { Emitter, Life, Radius, Span, Velocity } from "proton-engine";
import { ChevronLeft, ChevronRight, Pause, Play } from "lucide-react";
import { visualLayout, visualSize, type VisualScene, type VisualStep } from "./visualScene";
import { manimSource, motionCanvasSource } from "./visualExport";
import "./visualExplanation.css";

function useVisibleSurface(ref: React.RefObject<HTMLElement | null>) {
  const [visible, setVisible] = useState(false);
  useEffect(() => {
    const element = ref.current;
    if (!element) return;
    let intersects = false;
    const update = () => setVisible(intersects && !document.hidden);
    const observer = new IntersectionObserver(([entry]) => { intersects = entry.isIntersecting; update(); });
    observer.observe(element);
    document.addEventListener("visibilitychange", update);
    return () => {
      observer.disconnect();
      document.removeEventListener("visibilitychange", update);
    };
  }, [ref]);
  return visible;
}

function Diagram({ step, animate }: { step: VisualStep; animate: boolean }) {
  const container = useRef<HTMLDivElement>(null);
  const sparks = useRef<HTMLCanvasElement>(null);
  useEffect(() => {
    const host = container.current;
    if (!host) return;
    const { width, height } = visualSize;
    const stage = new Konva.Stage({ container: host, width, height, listening: false });
    const layer = new Konva.Layer({ listening: false });
    stage.add(layer.add(diagramShapes(step)));
    let lastWidth = 0;
    const resize = () => {
      const available = Math.min(width, host.clientWidth);
      if (!available || available === lastWidth) return;
      lastWidth = available;
      stage.size({ width: available, height: Math.round(height * available / width) });
      stage.scale({ x: available / width, y: available / width });
      stage.draw();
    };
    resize();
    const observer = new ResizeObserver(resize);
    observer.observe(host);
    return () => { observer.disconnect(); stage.destroy(); };
  }, [step]);

  useEffect(() => {
    const surface = sparks.current;
    const ctx = surface?.getContext("2d");
    if (!surface || !ctx || !animate || step.focus === undefined) return;
    const node = visualLayout(step).nodes[step.focus];
    const engine = new Proton();
    const emitter = new Emitter();
    emitter.p.set(node.x, visualSize.y - 25);
    emitter.addInitialize(new Life(0.35, 0.55), new Radius(1, 2.2), new Velocity(new Span(0.2, 0.55), new Span(-68, 68), "polar"));
    engine.addEmitter(emitter);
    for (let index = 0; index < 12; index++) emitter.createParticle();
    const began = performance.now();
    let previous = began;
    let frame: number;
    function draw(now: number) {
      if (!ctx || !surface) return;
      ctx.clearRect(0, 0, surface.width, surface.height);
      const elapsed = now - began;
      if (elapsed >= 550) return;
      engine.emittersUpdate(Math.min((now - previous) / 1000, 0.04));
      previous = now;
      ctx.fillStyle = "#dfc8ff";
      ctx.globalAlpha = (1 - elapsed / 550) * 0.75;
      for (const particle of emitter.particles) {
        ctx.beginPath();
        ctx.arc(particle.p.x, particle.p.y, particle.radius, 0, 2 * Math.PI);
        ctx.fill();
      }
      frame = requestAnimationFrame(draw);
    }
    frame = requestAnimationFrame(draw);
    return () => {
      cancelAnimationFrame(frame);
      engine.destroy();
      ctx.clearRect(0, 0, surface.width, surface.height);
    };
  }, [step, animate]);

  return <div className="visual-diagram" aria-hidden="true">
    <div ref={container} />
    <canvas ref={sparks} width={visualSize.width} height={visualSize.height} />
  </div>;
}

function diagramShapes(step: VisualStep) {
  const { box, y } = visualSize;
  const { nodes, edges } = visualLayout(step);
  const group = new Konva.Group({ listening: false });
  for (const edge of edges) {
    group.add(new Arrow({
      points: edge.points, stroke: "#ae98ea", fill: "#ae98ea", strokeWidth: 2, pointerLength: 7, pointerWidth: 8,
    }));
  }
  for (const node of nodes) {
    const x = node.x - box / 2;
    group.add(new Rect({
      x, y: y - 24, width: box, height: 48, cornerRadius: 9,
      fill: node.highlighted ? "#3d2c65" : "#1d2028", stroke: node.highlighted ? "#bca4ff" : "#5e5278", strokeWidth: 1.5,
    }));
    group.add(new Text({
      x: x + 8, y: y - 21, width: box - 16, height: 42, text: node.label,
      align: "center", verticalAlign: "middle", fontFamily: "system-ui", fontSize: 16, lineHeight: 1.15,
      fill: "#f5f1ff", wrap: "word", ellipsis: true,
    }));
  }
  return group;
}

async function visualPng(scene: VisualScene, index: number) {
  const width = visualSize.width;
  const step = scene.steps[index];
  const layout = new Konva.Group();
  try {
    const title = new Text({
      x: 24, y: 24, width: width - 108, text: scene.title,
      fontSize: 22, fontStyle: "bold", fontFamily: "system-ui", fill: "#f5f1ff", lineHeight: 1.2,
    });
    const stepNumber = new Text({
      x: width - 80, y: 28, width: 56, align: "right", text: `${index + 1} / ${scene.steps.length}`,
      fontSize: 13, fontFamily: "system-ui", fill: "#c9bfd8",
    });
    const shapes = diagramShapes(step).y(28 + title.height());
    const caption = new Text({
      x: 24, y: shapes.y() + visualSize.height - 12, width: width - 48, text: step.caption,
      fontSize: 17, fontFamily: "system-ui", fill: "#dfd8eb", lineHeight: 1.35,
    });
    const height = Math.ceil(caption.y() + caption.height() + 24);
    layout.add(new Rect({ width, height, fill: "#161820" }), title, stepNumber, shapes, caption);
    const canvas = layout.toCanvas({ x: 0, y: 0, width, height, pixelRatio: 2 });
    const blob = await new Promise<Blob | null>(resolve => canvas.toBlob(resolve, "image/png"));
    if (!blob) throw Error("The visual could not be rendered.");
    return new Uint8Array(await blob.arrayBuffer());
  } finally {
    layout.destroy();
  }
}

export default function VisualExplanation({ scene }: { scene: VisualScene }) {
  const card = useRef<HTMLElement>(null);
  const visible = useVisibleSurface(card);
  const reduced = useReducedMotion();
  const [index, setIndex] = useState(0);
  const [playing, setPlaying] = useState(false);
  const [exported, setExported] = useState<{ label: string; source: string }>();
  const [copyStatus, setCopyStatus] = useState("");
  const [savingPng, setSavingPng] = useState(false);
  const [pngStatus, setPngStatus] = useState("");
  const step = scene.steps[index];
  const last = index === scene.steps.length - 1;
  useEffect(() => {
    if (!playing || !visible || reduced || last) return;
    const timer = window.setTimeout(() => setIndex(index + 1), 2800);
    return () => window.clearTimeout(timer);
  }, [playing, visible, reduced, last, index]);

  function move(next: number) {
    setPlaying(false);
    setIndex(next);
  }

  function selectExport(kind: "motion" | "manim") {
    setCopyStatus("");
    setExported(kind === "motion"
      ? { label: "Motion Canvas · TSX", source: motionCanvasSource(scene) }
      : { label: "Manim Community · Python", source: manimSource(scene) });
  }

  async function savePng() {
    if (savingPng) return;
    setPlaying(false);
    setSavingPng(true);
    setPngStatus("");
    try {
      const saved = await invoke<boolean>("save_visual_png", await visualPng(scene, index));
      setPngStatus(saved ? "PNG saved." : "Save cancelled.");
    } catch (reason) {
      setPngStatus(reason instanceof Error ? reason.message : String(reason));
    } finally {
      setSavingPng(false);
    }
  }

  return <figure ref={card} className="visual-explanation">
    <figcaption><strong>{scene.title}</strong><span>{index + 1} / {scene.steps.length}</span></figcaption>
    <motion.div key={index} initial={visible && !reduced ? { opacity: 0.45 } : false}
      animate={{ opacity: 1 }} transition={{ duration: reduced ? 0 : 0.2 }}>
      <Diagram step={step} animate={visible && !reduced && index !== 0} />
    </motion.div>
    <div className="visual-caption" aria-live={playing && !last ? "off" : "polite"}>
      <p>{step.caption}</p>
      <p className="visual-text-guide">{step.nodes.join(" · ")}
        {step.links.length > 0 && <>. {step.links.map(([from, to]) => `${step.nodes[from]} → ${step.nodes[to]}`).join(" · ")}</>}
      </p>
    </div>
    {scene.steps.length > 1 && <div className="visual-controls" aria-label="Explanation controls">
      <button type="button" className="button" aria-label="Previous step" disabled={index === 0} onClick={() => move(index - 1)}><ChevronLeft size={16} aria-hidden="true" /></button>
      {!reduced && <button type="button" className="button" onClick={() => {
        if (playing && !last) { setPlaying(false); return; }
        if (last) setIndex(0);
        setPlaying(true);
      }}>{playing && !last ? <><Pause size={14} aria-hidden="true" /> Pause</> : <><Play size={14} aria-hidden="true" /> Play</>}</button>}
      <button type="button" className="button" aria-label="Next step" disabled={last} onClick={() => move(index + 1)}><ChevronRight size={16} aria-hidden="true" /></button>
    </div>}
    <details className="visual-source">
      <summary>Export visual</summary>
      <div className="visual-controls">
        <button type="button" className="button" disabled={savingPng} onClick={() => void savePng()}>
          {savingPng ? "Saving…" : "Save step as PNG"}
        </button>
        <button type="button" className="button" onClick={() => selectExport("motion")}>Motion Canvas</button>
        <button type="button" className="button" onClick={() => selectExport("manim")}>Manim</button>
      </div>
      {pngStatus && <p role="status">{pngStatus}</p>}
      {exported && <div className="stack">
        <label>{exported.label}<textarea readOnly value={exported.source} rows={7} spellCheck={false} /></label>
        <button type="button" className="button self-start" onClick={() => {
          void navigator.clipboard.writeText(exported.source).then(() => setCopyStatus("Source copied."))
            .catch(() => setCopyStatus("Select and copy the source above."));
        }}>Copy source</button>
        <small role="status">{copyStatus}</small>
      </div>}
    </details>
  </figure>;
}
