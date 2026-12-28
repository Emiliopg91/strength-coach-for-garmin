import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { Modal } from "@/components/Dialogs/Modal";
import { JSX, ReactNode, useContext } from "react";

/** A metric of a group: its label and value as shown. */
export type Metric = [label: string, value: ReactNode];

/** Metrics about the same. */
export type MetricGroup = {
    title: string;
    metrics: Metric[];
};

type Props = {
    /** Local midnight of the day, Unix seconds */
    date: number;
    /** Shown before the groups */
    note?: string;
    groups?: MetricGroup[];
    /** Buttons of the title bar */
    actions?: JSX.Element;
    /** Shown after the groups */
    children?: ReactNode;
    onClose: () => void;
    /** Takes the whole width up to this breakpoint; without it the dialog fits its content */
    size?: "sm" | "md";
};

/** The metrics of a day, each group in its box. */
export function DayDetailsModal({
    date,
    note,
    groups = [],
    actions,
    children,
    onClose,
    size,
}: Props) {
    const { translate, formatDate } = useContext(I18nSettingsContext);

    return (
        <Modal
            size={size}
            onClose={onClose}
            header={<span>{formatDate(date)}</span>}
            actions={actions}
            body={
                <>
                    {note && <p className="health-details-pending">{note}</p>}
                    {groups.map(({ title, metrics }) => (
                        <fieldset key={title} className="health-details-group">
                            <legend>{translate(title)}</legend>
                            <table>
                                <colgroup>
                                    <col className="col-200" />
                                    <col className="col-150" />
                                </colgroup>
                                <tbody>
                                    {metrics.map(([label, shown]) => (
                                        <tr key={label}>
                                            <td>{translate(label)}:</td>
                                            <td className="num">{shown}</td>
                                        </tr>
                                    ))}
                                </tbody>
                            </table>
                        </fieldset>
                    ))}
                    {children}
                </>
            }
        />
    );
}
