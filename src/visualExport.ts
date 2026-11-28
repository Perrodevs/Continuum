import { visualLayout, visualSize, type VisualScene } from "./visualScene";

function exportSteps(scene: VisualScene) {
  return scene.steps.map((step) => ({ caption: step.caption, ...visualLayout(step) }));
}

export function motionCanvasSource(scene: VisualScene): string {
  return `/** Standalone Motion Canvas scene. Add to src/scenes in your Motion Canvas project. */
import {makeScene2D, Rect, Line, Txt} from "@motion-canvas/2d";
import {waitFor} from "@motion-canvas/core";

const title = ${JSON.stringify(scene.title)};
const steps = ${JSON.stringify(exportSteps(scene), null, 2)};

export default makeScene2D(function* (view) {
  view.fill("#111318");
  view.add(<Txt text={title} y={-150} fill="#f5f1ff" fontSize={40} />);
  for (const step of steps) {
    const stage = <Rect />;
    view.add(stage);
    for (const edge of step.edges) {
      const points: [number, number][] = [];
      for (let i = 0; i < edge.points.length; i += 2) {
        points.push([edge.points[i] - ${visualSize.width / 2}, edge.points[i + 1] - ${visualSize.y}]);
      }
      stage.add(<Line points={points} stroke="#a78bfa" lineWidth={3} endArrow />);
    }
    for (const node of step.nodes) {
      stage.add(<Rect x={node.x - ${visualSize.width / 2}} width={${visualSize.box}} height={48}
        radius={9} fill={node.highlighted ? "#3d2c65" : "#1d2028"} stroke="#a78bfa" lineWidth={2}>
        <Txt text={node.label} fill="#f5f1ff" width={110} textWrap fontSize={16} />
      </Rect>);
    }
    stage.add(<Txt text={step.caption} y={90} width={700} textWrap fill="#f5f1ff" fontSize={24} />);
    stage.opacity(0);
    yield* stage.opacity(1, 0.25);
    yield* waitFor(2.5);
    stage.remove();
  }
});
`;
}

export function manimSource(scene: VisualScene): string {
  const data = JSON.stringify({ title: scene.title, steps: exportSteps(scene) });
  return `# Standalone Manim Community scene.
import json
from manim import Arrow, Create, FadeIn, FadeOut, Line, RoundedRectangle, Scene, Text, VGroup
import numpy as np

DATA = json.loads(${JSON.stringify(data)})

def point(x, y):
    return np.array([(x - ${visualSize.width / 2}) / 64, (${visualSize.y} - y) / 64, 0.0])

class ContinuumExplanation(Scene):
    def construct(self):
        self.camera.background_color = "#111318"
        title = Text(DATA["title"], font_size=32).move_to([0, 2.6, 0])
        if title.width > 12:
            title.scale_to_fit_width(12)
        self.add(title)
        for step in DATA["steps"]:
            cards = VGroup()
            arrows = VGroup()
            for edge in step["edges"]:
                points = [point(x, y) for x, y in zip(edge["points"][::2], edge["points"][1::2])]
                for start, end in zip(points[:-2], points[1:-1]):
                    arrows.add(Line(start, end, color="#a78bfa"))
                arrows.add(Arrow(points[-2], points[-1], buff=0, color="#a78bfa"))
            for node in step["nodes"]:
                card = RoundedRectangle(width=2, height=0.75, corner_radius=0.12, color="#a78bfa")
                card.set_fill("#3d2c65" if node["highlighted"] else "#1d2028", opacity=1)
                card.move_to(point(node["x"], ${visualSize.y}))
                text = Text(node["label"], font_size=20)
                if text.width > 1.7:
                    text.scale_to_fit_width(1.7)
                cards.add(card, text.move_to(card))
            caption = Text(step["caption"], font_size=23).move_to([0, -1.55, 0])
            if caption.width > 12:
                caption.scale_to_fit_width(12)
            self.play(FadeIn(cards), FadeIn(caption), run_time=0.25)
            if len(arrows):
                self.play(Create(arrows), run_time=0.25)
            self.wait(2.5)
            self.play(FadeOut(VGroup(cards, arrows, caption)), run_time=0.2)
`;
}
