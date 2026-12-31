import { dirname, join } from "node:path";

const outfile = process.argv[2];

if (!outfile) {
  console.error("usage: bun scripts/build.ts <output file>");
  process.exit(1);
}

const nativeEntry = Bun.resolveSync("@gpuix/native", import.meta.dir);
const bundledEntry = join(dirname(nativeEntry), "index.cjs");

const result = await Bun.build({
  entrypoints: ["src/empty-window.tsx"],
  compile: { outfile, windows: { hideConsole: true } },
  plugins: [
    {
      name: "bundle-gpuix-native",
      setup(build) {
        build.onResolve({ filter: /^@gpuix\/native$/ }, () => ({ path: bundledEntry }));
      },
    },
  ],
});

for (const log of result.logs) console.log(log.message);
console.log(result.success ? `built ${outfile}` : "build failed");
