import { ReactNode } from "react";

type Props<T> = {
    label: string;
    entries: T[];
    render: (entry: T) => ReactNode;
};

export function MetricCompareRow<T>({ label, entries, render }: Props<T>) {
    return (
        <tr>
            <td>{label}:</td>
            {entries.map((entry, idx) => (
                <td key={"entry-" + idx} className="num">
                    {render(entry)}
                </td>
            ))}
        </tr>
    );
}
