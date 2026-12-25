import { defineConfig, exports } from "cf/config";

// The old address, which only sends visitors on: `cd server/moved && npx cf deploy`.
export default defineConfig({
	worker: {
		name: "open-rts",
		compatibilityDate: "2026-12-01",
		entrypoint: "index.js",
		exports: {
			Room: exports.durableObject({ storage: "sqlite" }),
			Lobby: exports.durableObject({ storage: "sqlite" }),
		},
	},
});
