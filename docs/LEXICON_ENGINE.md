# Lexicon Engine

Lexicon renders decorative animated ASCII in Continuum's purple accent. Singularity draws a spiral and accretion ring. Infinity draws two crossing loops. Wave draws three overlapping ribbons. Void draws a broken rim around a dark center. The text is purpose-built typography. It contains no conversation content, model data or device identifiers.

The component updates one text surface at most 20 times per second. Every frame uses a fixed grid of 60 by 22 glyphs. Motion speeds range from 0 to 2×, and zero leaves a static image. The operating system's reduced-motion preference also forces a static image. The animation timer stops when WebKit marks the document hidden, when the window loses focus, or when the component leaves the viewport. The blur guard also stops animation when the window is minimized. Cleanup removes the timer and its observers. The frame stays decorative for assistive technology so animation does not interrupt status announcements.

Presence may pass a normalized intensity. It varies glyph brightness only, stays static when motion is disabled and carries no operational meaning in Lexicon. The readable Presence label identifies the backend state independently. Lexicon needs no models, network, canvas context or extra dependencies.

## Verification

Three targeted Node tests passed. They check that modes produce distinct periodic frames within fixed bounds, all pause conditions suppress animation, and invalid speed, intensity and time inputs stay bounded. The two TypeScript modules also passed a targeted strict type check.

Generating 500 warm frames per mode with Node 26.13.0 on the Apple Silicon development Mac took 0.038–0.062 ms at the median and 0.054–0.101 ms at p95. This measures the ASCII generator. Native WebKit painting and energy use require separate measurement.
