import type { ComponentProps } from 'react';

const variants = {
    primary: 'bg-primary text-primary-foreground hover:bg-primary/90',
    soft: 'bg-primary/10 text-primary hover:bg-primary hover:text-primary-foreground',
    outline: 'border border-input bg-card hover:bg-accent hover:text-accent-foreground',
    destructive: 'bg-destructive text-white hover:bg-destructive/90',
    ghost: 'hover:bg-accent hover:text-accent-foreground',
};

type Props = ComponentProps<'button'> & { variant?: keyof typeof variants };

/** Pass `disabled={processing}` to submit buttons, so an action isn't sent twice. */
export default function Button({ variant = 'primary', type = 'button', className = '', ...props }: Props) {
    return (
        <button
            type={type}
            className={`inline-flex items-center justify-center gap-2 rounded-md px-3 py-2 text-sm font-medium disabled:pointer-events-none disabled:opacity-50 ${variants[variant]} ${className}`}
            {...props}
        />
    );
}
