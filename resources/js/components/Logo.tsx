/** The anvil from public/anvilpress-icon.svg; the outline follows the text colour, so it works in both themes. */
export function Logo({ className = '' }: { className?: string }) {
    return (
        <svg viewBox="-.5 -.5 91 49.6" width="52" height="28" aria-hidden className={className}>
            <path
                fill="currentColor"
                stroke="currentColor"
                strokeWidth=".6"
                d="M30.4 0 90 0 90 4.4 35 4.4 30.4 17.8ZM0 4.8 25.4 4.8 25.4 14.4ZM70.2 15.8 49.8 27.6 63.4 41.6 77 41.6 72.4 37.2 65.8 35 62.4 26.8ZM45.6 33.6 35.6 41.8 35.6 48.4 42.8 44.4Z"
            />
            <path
                fill="#E43717"
                d="M0 5.2 25.4 14.6V21.6C16 20.6 5 16 0 5.2ZM25.4 2.8 30.4 2.8 30.4 24 25.4 24ZM30.4 17.8 35 4.6 90 4.6 89 9.4 70.2 15.6 49.6 27.6 63.4 41.8 77.2 41.8 77.2 48.6 63.6 48.6 56.4 44.6 43.2 44.6 46 33 35.6 41.8 35.6 48.6 22 48.6 22 41.8 26.6 37.6 33.4 34.8 35.8 28 32.2 24 30.4 24Z"
            />
        </svg>
    );
}
