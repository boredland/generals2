import { defineWranglerConfig } from "wrangler/experimental-config";

// scripts/build-web.sh fills it.
export default defineWranglerConfig({
	assetsDirectory: "dist/web",
});
