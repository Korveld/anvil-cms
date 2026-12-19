/**
 * In development, Laravel's reload script keeps an EventSource open to the app. Chrome keeps that
 * connection alive for pages in the back/forward cache, and after a few navigations six of them use
 * up its HTTP/1.1 limit for the host, so every later request stalls. Closing the streams when a page
 * is hidden frees the connections; the page that becomes visible opens its own stream as usual.
 */
export function releaseReloadStreamsOnPageHide(): void {
    const NativeEventSource = window.EventSource;
    const streams = new Set<EventSource>();

    window.EventSource = class extends NativeEventSource {
        constructor(url: string | URL, init?: EventSourceInit) {
            super(url, init);
            streams.add(this);
        }
    };

    window.addEventListener('pagehide', () => {
        streams.forEach((stream) => stream.close());
        streams.clear();
    });
}
