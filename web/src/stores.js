export const wsStore = {
  ws: null,
  url: null,
  retry: null,
  frames: 0,
  connected: false,
  connecting: false,
  listeners: [],

  send(msg) {
    if (this.ws && this.ws.readyState === 1) {
      this.ws.send(JSON.stringify(msg));
    }
  },

  connect(host, token) {
    this.disconnect();
    this.connecting = true;
    this.notify();

    const proto = location.protocol === 'https:' ? 'wss:' : 'ws:';
    this.ws = new WebSocket(`${proto}//${host}/ws`);

    this.ws.onopen = () => {
      this.connecting = false;
      this.connected = true;
      this.notify();
      this.send({ t: 'auth', token });
    };

    this.ws.onmessage = (e) => {
      const old = this.url;
      this.url = URL.createObjectURL(new Blob([e.data], { type: 'image/jpeg' }));
      if (old) URL.revokeObjectURL(old);
      this.frames++;
      this.notify();
    };

    this.ws.onclose = () => {
      this.connected = false;
      this.connecting = false;
      this.notify();
      this.retry = setTimeout(() => this.connect(host, token), 3000);
    };
  },

  disconnect() {
    if (this.retry) clearTimeout(this.retry);
    if (this.ws) {
      this.ws.onclose = null;
      this.ws.close();
      this.ws = null;
    }
    this.connected = false;
    this.connecting = false;
    this.url = null;
    this.notify();
  },

  subscribe(fn) {
    this.listeners.push(fn);
    return () => {
      this.listeners = this.listeners.filter((l) => l !== fn);
    };
  },

  notify() {
    this.listeners.forEach((fn) => fn());
  },
};

export const fpsStore = {
  frames: 0,
  last: 0,
  fps: 0,

  tick(now) {
    if (!this.last) this.last = now;
    this.frames++;
    if (now - this.last >= 1000) {
      this.fps = this.frames;
      this.frames = 0;
      this.last = now;
      return true;
    }
    return false;
  },
};
