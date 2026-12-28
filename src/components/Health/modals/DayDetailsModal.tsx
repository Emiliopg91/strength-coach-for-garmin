import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { Modal } from "@/components/Dialogs/Modal";
import { ReactNode, useContext } from "react";

/** A metric of a group: its label and value as shown. */
export type Metric = [label: string, value: ReactNode];

/** Metrics about the same, with what goes below them, if anything. */
export type MetricGroup = {
    title: string;
    metrics: Metric[];
    footer?: ReactNode;
};

type Props = {
    /** Local midnight of the day, Unix seconds */
    date: number;
    /** Shown before the groups */
    note?: string;
    groups: MetricGroup[];
    onClose: () => void;
};

/** The metrics of a day, each group in its box. */
export function DayDetailsModal({ date, note, groups, onClose }: Props) {
    const { translate, formatDate } = useContext(I18nSettingsContext);

    return (
        <Modal
            onClose={onClose}
            header={<span>{formatDate(date)}</span>}
            body={
                <>
                    {note && <p className="health-details-pending">{note}</p>}
                    {groups.map(({ title, metrics, footer }) => (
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
                            {footer}
                        </fieldset>
                    ))}
                </>
            }
        />
    );
}
