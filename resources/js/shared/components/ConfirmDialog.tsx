import Button from '@/shared/components/Button';
import Dialog from '@/shared/components/Dialog';

interface Props {
    open: boolean;
    title: string;
    description: string;
    confirmLabel: string;
    processing: boolean;
    onConfirm: () => void;
    onClose: () => void;
}

/** Asks before a destructive action. */
export default function ConfirmDialog({
    open,
    title,
    description,
    confirmLabel,
    processing,
    onConfirm,
    onClose,
}: Props) {
    return (
        <Dialog open={open} title={title} onClose={onClose}>
            <p className="text-sm text-muted-foreground">{description}</p>
            <div className="flex justify-end gap-2">
                <Button variant="outline" onClick={onClose}>
                    Cancel
                </Button>
                <Button variant="destructive" disabled={processing} onClick={onConfirm}>
                    {confirmLabel}
                </Button>
            </div>
        </Dialog>
    );
}
