const root = document.querySelector('[data-observation-gate]');
if (!root) return;
const listeners = new AbortController();
let end;
const lifetime = new Promise(resolve => { end = resolve; });
function lock() {
    // Conceal records immediately, before the native UI receives the message.
    const records = root.querySelector('[data-observation-private]');
    if (records) records.hidden = true;
    dioxus.send(true);
}
document.addEventListener('visibilitychange', () => { if (document.hidden) lock(); }, {signal: listeners.signal});
window.addEventListener('saksham:pause', lock, {signal: listeners.signal});
const observer = new MutationObserver(() => { if (!root.isConnected) end(); });
observer.observe(document.body, {childList: true, subtree: true});
if (document.hidden) lock();
if (!root.isConnected) end();
await lifetime;
listeners.abort();
observer.disconnect();
