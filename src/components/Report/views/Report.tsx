import { JSX, useContext, useEffect, useState } from "react";
import Cover from "../sections/Cover";
import BodySection from "../sections/BodySection";
import MeasurementsSection from "../sections/MeasurementsSection";
import ExercisesSection from "../sections/ExercisesSection";
import { AppContext } from "@/context/AppContext";
import { BackendClient } from "@/utils/backend/client";
import { ReportData } from "@/utils/backend/models";
import ContentTable from "../sections/ContentTable";
import ActivitiesSection from "../sections/ActivitiesSection";
import NotesSection from "../sections/NotesSection";

type Props = {
    beginDate: number;
    endDate: number;
};

export default function Report({ beginDate, endDate }: Props): JSX.Element {
    const { appReady } = useContext(AppContext);
    const [data, setData] = useState<ReportData>();

    useEffect(() => {
        if (!appReady) return;
        // Everything the sections need, fetched at once so the report renders in a single pass
        BackendClient.getReportData(beginDate, endDate).then(setData);
    }, [appReady, beginDate, endDate]);

    // Children's effects run before this one, so every section is already in the DOM.
    // Sections must stay pure (no fetching of their own) for this to hold
    useEffect(() => {
        if (!data) return;
        (async () => {
            // The window is never shown, so no frames are painted (rAF and ResizeObserver
            // stay suspended): printing lays out the DOM on its own, only fonts must be loaded
            await document.fonts.ready;
            await BackendClient.reportReady();
        })();
    }, [data]);

    if (!data) {
        return <></>;
    }

    return (
        <>
            <Cover beginDate={beginDate} endDate={endDate} user={data.user} />
            <ContentTable data={data} />
            <NotesSection />
            <BodySection
                bodyComposition={data.bodyComposition}
                height={data.user.height}
            />
            <MeasurementsSection measurements={data.bodyMeasurements} />
            <ActivitiesSection
                activities={data.activities}
                exercises={data.exercises}
            />
            <ExercisesSection exercises={data.exercises} />
        </>
    );
}
