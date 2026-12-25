export interface Counts {
    paid: number;
    unpaid: number;
    paid_zero: number;
}

const slices = [
    { key: 'paid', label: 'Paid', stroke: 'stroke-success', swatch: 'bg-success' },
    { key: 'unpaid', label: 'Unpaid', stroke: 'stroke-destructive', swatch: 'bg-destructive' },
    { key: 'paid_zero', label: 'No charge', stroke: 'stroke-muted-foreground', swatch: 'bg-muted-foreground' },
] as const;

const radius = 40;
const circumference = 2 * Math.PI * radius;
// In viewBox units: 2px at the rendered size.
const gap = 1;

export default function StatusDonut({ counts }: { counts: Counts }) {
    const total = slices.reduce((sum, { key }) => sum + counts[key], 0);
    const visible = slices.filter(({ key }) => counts[key] > 0);
    const arcs = visible.map((slice, index) => {
        const before = visible.slice(0, index).reduce((sum, { key }) => sum + counts[key], 0);
        const length = (counts[slice.key] / total) * circumference;

        return {
            ...slice,
            start: (before / total) * circumference,
            // A lone slice is a full ring, with nothing to be separated from.
            length: visible.length > 1 ? Math.max(length - gap, 0) : length,
        };
    });

    return (
        <div className="mt-4 flex flex-wrap items-center justify-center gap-6">
            <svg viewBox="0 0 100 100" className="size-48" aria-hidden="true">
                {arcs.map((arc) => (
                    <circle
                        key={arc.key}
                        cx="50"
                        cy="50"
                        r={radius}
                        fill="none"
                        strokeWidth="12"
                        strokeDasharray={`${arc.length} ${circumference - arc.length}`}
                        strokeDashoffset={-arc.start}
                        transform="rotate(-90 50 50)"
                        className={arc.stroke}
                    >
                        <title>{`${arc.label}: ${counts[arc.key]}`}</title>
                    </circle>
                ))}
                <text
                    x="50"
                    y="50"
                    textAnchor="middle"
                    dominantBaseline="central"
                    className="fill-foreground text-lg font-semibold"
                >
                    {total}
                </text>
            </svg>

            <p className="sr-only">Total: {total}</p>
            <ul className="flex flex-col gap-2 text-sm">
                {slices.map(({ key, label, swatch }) => (
                    <li key={key} className="flex items-center gap-2">
                        <span aria-hidden="true" className={`size-3 rounded-sm ${swatch}`} />
                        {label}
                        <span className="ml-auto pl-4 font-medium tabular-nums">{counts[key]}</span>
                    </li>
                ))}
            </ul>
        </div>
    );
}
