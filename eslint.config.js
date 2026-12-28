import js from "@eslint/js";
import prettier from "eslint-config-prettier";
import reactHooks from "eslint-plugin-react-hooks";
import { defineConfig, globalIgnores } from "eslint/config";
import tseslint from "typescript-eslint";

export default defineConfig([
  globalIgnores([
    "**/dist/",
    "**/.output/",
    "**/.wxt/",
    "target/",
    "app/src-tauri/",
    "spikes/",
  ]),
  js.configs.recommended,
  tseslint.configs.recommended,
  { files: ["app/**/*.tsx"], ...reactHooks.configs.flat.recommended },
  prettier,
]);
