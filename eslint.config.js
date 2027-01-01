import js from "@eslint/js";
import { defineConfig, globalIgnores } from "eslint/config";
import svelte from "eslint-plugin-svelte";
import ts from "typescript-eslint";

export default defineConfig(
  globalIgnores([
    "dist/",
    "target/",
    "src-tauri/gen/",
    "src/paraglide/",
    "project.inlang/cache/",
  ]),
  js.configs.recommended,
  ts.configs.recommended,
  svelte.configs.recommended,
  {
    files: ["**/*.svelte"],
    languageOptions: {
      globals: { document: "readonly" },
      parserOptions: { parser: ts.parser },
    },
  },
);
