import { createRequire } from "node:module";
import { homedir } from "node:os";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";

const prefix = process.env.RICEMATH_JS_TOOLS ?? `${homedir()}/.local/share/ricemath-js-tools`;
const requireTool = createRequire(resolve(prefix, "package.json"));
const tseslint = requireTool("typescript-eslint");
const ts = requireTool("typescript");
const root = fileURLToPath(new URL(".", import.meta.url));
const parsed = ts.getParsedCommandLineOfConfigFile(resolve(root, "tsconfig.json"), {}, ts.sys);
if (!parsed) throw new Error("Cannot read Excel tsconfig");
const tests = ts.sys.readDirectory(root, [".ts"], undefined, ["tests/**/*.ts"]);
const program = ts.createProgram([...parsed.fileNames, ...tests], {
  ...parsed.options,
  types: ["node"],
  typeRoots: [resolve(prefix, "node_modules/@types")],
});
export default tseslint.config({
  files: ["excel/src/**/*.ts", "excel/tests/**/*.ts"],
  extends: [...tseslint.configs.strictTypeChecked, ...tseslint.configs.stylisticTypeChecked],
  languageOptions: { parserOptions: { programs: [program], tsconfigRootDir: root } },
  rules: {
    "no-warning-comments": "error",
    "@typescript-eslint/explicit-function-return-type": "error",
    "max-lines-per-function": ["error", 80],
    complexity: ["error", 20],
  },
});
