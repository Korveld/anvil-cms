import type { ButtonHTMLAttributes, ReactNode } from 'react';

export type Status = 'draft' | 'scheduled' | 'published';

type Variant = 'primary' | 'secondary' | 'ghost' | 'danger';

const variants: Record<Variant, string> = {
    primary: 'bg-accent text-white hover:bg-accent-hover',
    secondary: 'border border-line-strong bg-surface text-fg hover:bg-elevated',
    ghost: 'text-fg-secondary hover:bg-elevated hover:text-fg',
    danger: 'border border-danger/40 text-danger hover:bg-danger/10',
};

export function Button({
    variant = 'primary',
    className = '',
    ...props
}: ButtonHTMLAttributes<HTMLButtonElement> & { variant?: Variant }) {
    return (
        <button
            type="button"
            className={`inline-flex items-center justify-center gap-2 rounded-md px-3.5 py-2 text-sm font-medium transition-colors disabled:pointer-events-none disabled:opacity-50 ${variants[variant]} ${className}`}
            {...props}
        />
    );
}

const badgeTones = {
    neutral: 'border-line-strong bg-elevated text-fg-secondary',
    success: 'border-success/30 bg-success/10 text-success',
    warning: 'border-warning/30 bg-warning/10 text-warning',
    danger: 'border-danger/30 bg-danger/10 text-danger',
};

export function Badge({ tone = 'neutral', children }: { tone?: keyof typeof badgeTones; children: ReactNode }) {
    return (
        <span
            className={`inline-flex items-center rounded-full border px-2 py-0.5 text-xs font-medium ${badgeTones[tone]}`}
        >
            {children}
        </span>
    );
}

export function StatusBadge({ status }: { status: Status }) {
    if (status === 'published') return <Badge tone="success">Published</Badge>;
    if (status === 'scheduled') return <Badge>Scheduled</Badge>;

    return <Badge tone="warning">Draft</Badge>;
}

export function FieldError({ message }: { message?: string }) {
    return message ? <p className="mt-1.5 text-sm text-danger">{message}</p> : null;
}

export const controlClasses =
    'block w-full rounded-md border border-line-strong bg-surface px-3 py-2 text-sm text-fg placeholder:text-fg-muted focus:border-accent focus:ring-2 focus:ring-accent/30 focus:outline-none';

/**
 * A plain form for actions that end on a server-rendered admin page, which an Inertia visit can't display...
 */
export function NativeForm({
    action,
    method,
    children,
    onSubmit,
}: {
    action: string;
    method: 'POST' | 'DELETE';
    children: ReactNode;
    onSubmit?: () => void;
}) {
    const token = document.querySelector<HTMLMetaElement>('meta[name="csrf-token"]')?.content ?? '';

    return (
        <form method="POST" action={action} onSubmit={onSubmit}>
            <input type="hidden" name="_token" value={token} />
            {method !== 'POST' && <input type="hidden" name="_method" value={method} />}
            {children}
        </form>
    );
}
