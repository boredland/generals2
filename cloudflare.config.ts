import { bindings, defineConfig, exports } from "cf/config";

// The site and the game as static files, and the multiplayer server (server/index.js).
// The account comes from CLOUDFLARE_ACCOUNT_ID, or the login's only one.
export default defineConfig({
	worker: {
		name: "half-past-zero",
		compatibilityDate: "2026-12-01",
		entrypoint: "server/index.js",
		assets: {
			runWorkerFirst: ["/api/*"],
		},
		env: {
			ASSETS: bindings.assets(),
			ROOM: bindings.durableObject({ worker: "half-past-zero", exportName: "Room" }),
			LOBBY: bindings.durableObject({ worker: "half-past-zero", exportName: "Lobby" }),
		},
		exports: {
			Room: exports.durableObject({ storage: "sqlite" }),
			Lobby: exports.durableObject({ storage: "sqlite" }),
		},
	},
});
