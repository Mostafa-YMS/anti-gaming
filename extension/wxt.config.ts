import { defineConfig } from "wxt";

export default defineConfig({
  manifest: {
    name: "Anti Gaming",
    description: "Tells the Anti Gaming app which site is in front.",
    browser_specific_settings: {
      gecko: { id: "anti-gaming@mostafa-yms.github.io" },
    },
  },
});
