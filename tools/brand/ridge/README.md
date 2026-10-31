# Onboarding ridge art

Stippled terrain and horn arcs for the setup screens. No dependencies; the same seed gives the same art.

```bash
node tools/brand/ridge/render.mjs /tmp/ridge > /tmp/ridge/crest.json
```

Encode each PNG with `cwebp -q 40 -alpha_q 45 -m 6 -exact` (`-q 30 -alpha_q 30` for the sky) into
`apps/web/src/onboarding/art/`. The art is used as a CSS mask, so its colour comes from the theme. `crest.json` feeds
`apps/web/src/onboarding/onboarding-ridge-crest.ts`, which keeps the climber on the crest.
