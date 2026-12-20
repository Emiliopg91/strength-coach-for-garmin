import EmojiEventsIcon from "@mui/icons-material/EmojiEvents";

type Props = {
    /// Holds a current personal record
    current: boolean;
    /// Was a personal record when it was performed
    past: boolean;
    small?: boolean;
    className?: string;
};

/// Gold trophy for a current personal record, silver for one already beaten, nothing otherwise.
export function RecordTrophy({ current, past, small, className }: Props) {
    if (!current && !past) return null;

    return (
        <EmojiEventsIcon
            fontSize={small ? "small" : undefined}
            className={[
                "trophy-icon",
                !current && "trophy-icon-past",
                className,
            ]
                .filter(Boolean)
                .join(" ")}
        />
    );
}
