import { JSX, useContext } from "react";
import PageContent from "../layout/PageContent";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { ReportData } from "@/utils/backend/models";

type Props = {
    data: ReportData;
};

export default function SummarySection({ data }: Props): JSX.Element {
    const { translate } = useContext(I18nSettingsContext);

    return (
        <PageContent>
            <h2>{translate("summary")}</h2>
            <div className="section-container">
                <b>{translate("body_composition_entries") + ": "}</b>
                {data.bodyComposition.length}
                <br />
                <b>{translate("activities") + ": "}</b>
                {data.activities.length}
                <br />
                <b>{translate("exercises") + ": "}</b>
                {data.exercises.length}
                <br />
            </div>
        </PageContent>
    );
}
