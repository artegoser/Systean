# Systean site

SvelteKit frontend for the Systean Rust engine.

The frontend does not read `language/*.toml` directly. `pnpm dev`, `pnpm check`, and `pnpm build` first compile `crates/systean-wasm` through `scripts/build-wasm.sh`. The browser then initializes the generated WebAssembly module through `#lib/engine/index.js`.

```bash
pnpm check
pnpm build
pnpm dev
```

Generated WASM bindings live in `src/lib/wasm/pkg/` and are intentionally ignored by Git.

pnpm build-script approvals are committed in `pnpm-workspace.yaml`. The site explicitly allows `esbuild` and `@tailwindcss/oxide`, so a fresh checkout does not depend on machine-local `pnpm approve-builds` state.

## Deploy to Vercel

The production branch is `main`. Set the Vercel project’s root directory to `site` and enable **Include source files outside of the Root Directory in the Build Step**. The build reads the Cargo workspace, alphabet, and lexicon from the repository root.

Use Node.js 26. The commands in `vercel.json` invoke the pnpm version pinned in `package.json`. The SvelteKit adapter writes the deployment to `.vercel/output`. Rust 1.95 or later is required. The hosted build selects stable Rust and installs its WebAssembly target.
