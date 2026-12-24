// The game's old address, open-rts: everything there now lives at the new one.
import { DurableObject } from 'cloudflare:workers';

const HOME = 'half-past-zero.boredland.workers.dev';

export default {
  fetch(request) {
    const url = new URL(request.url);
    url.host = HOME;
    // An invitation is sent on with its code; 308 keeps whatever else was asked for.
    return Response.redirect(url.href, 308);
  },
};

// The old server's classes: this worker still owns them, and holds nothing in them.
export class Room extends DurableObject {}
export class Lobby extends DurableObject {}
