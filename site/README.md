# Systean site

SvelteKit frontend for the Systean Rust engine.

The frontend does not read `language/*.toml` directly. `pnpm dev`, `pnpm check`, and `pnpm build` first compile `crates/systean-wasm` through `scripts/build-wasm.sh`, then the browser initializes the generated WebAssembly module through `$lib/engine`.

```bash
pnpm check
pnpm build
pnpm dev
```

Generated WASM bindings live in `src/lib/wasm/pkg/` and are intentionally ignored by Git.

pnpm build-script approvals are committed in `pnpm-workspace.yaml`. The site explicitly allows `esbuild` and `@tailwindcss/oxide`, so a fresh checkout does not depend on machine-local `pnpm approve-builds` state.

## Deploy to Vercel

The production branch is `main`. Set the Vercel project’s root directory to `site` and enable **Include source files outside of the Root Directory in the Build Step**. The build reads the Cargo workspace, alphabet, and lexicon from the repository root.

Use Node.js 24. `vercel.json` runs the pinned pnpm version through Corepack, and the SvelteKit adapter writes the deployment to `.vercel/output`. The build sets up the Rust WebAssembly target and installs Rust on Vercel if needed.
