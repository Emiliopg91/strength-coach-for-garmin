import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { ActivityStepDto, StepType } from "@/utils/backend/models";
import { Fragment, useContext, useState } from "react";
import { FormControlLabel, Switch, Tooltip } from "@mui/material";
import { RecordTrophy } from "@/components/Activities/RecordTrophy";
import { AppContext, ExerciseOption } from "@/context/AppContext";
import { ExerciseField } from "@/components/Fields/ExerciseField";
import { RepetitionsField } from "@/components/Fields/RepetitionsField";
import { WeightField } from "@/components/Fields/WeightField";
import { ActivityUtils } from "@/utils/ActivityUtils";

/** Trophy of the set over its intensity and performance, at the end of its row. */
function SetMarks({ serie }: { serie: ActivityStepDto }) {
    const { translate } = useContext(I18nSettingsContext);

    return (
        <span className="activity-sets-marks">
            <RecordTrophy current={serie.pr} past={serie.wasPr} small />
            {(["intensity", "performance"] as const).map(
                (key) =>
                    serie[key] !== null && (
                        <Tooltip
                            key={key}
                            title={`${translate(key)}: ${translate(`${key}_tooltip`)}`}
                        >
                            <span className={`activity-sets-${key}`}>
                                {serie[key]} %
                            </span>
                        </Tooltip>
                    ),
            )}
        </span>
    );
}

type Props = {
    series: ActivityStepDto[];
    onUpdateSerieRepsWeight: (
        idx: number,
        field: "reps" | "weight" | "repsRef" | "weightRef",
        value: number | null,
    ) => void;
    onUpdateSerieExercise: (idx: number, category: number, id: number) => void;
};

// Working sets, including those of free sessions whose exercise the watch didn't recognize
const isExerciseSet = (serie: ActivityStepDto) =>
    serie.exCat != null || serie.kind == StepType.Exercise;

export function ActivitySetsTable({
    series,
    onUpdateSerieRepsWeight,
    onUpdateSerieExercise,
}: Props) {
    const { translate, formatDuration } = useContext(I18nSettingsContext);
    // Without catalog the exercise name is rendered as plain text instead of a selector
    const { exercisesCatalog, exerciseName } = useContext(AppContext);

    const [hasRests] = useState(
        series.find((s) => s.kind == StepType.Rest) !== undefined,
    );

    // Targets come from the workout followed: without any, sets get no target fields to fill
    const [hasTargets] = useState(
        series.some((s) => s.repsRef != null || s.weightRef != null),
    );

    const [groupedSets, setGroupedSets] = useState(false);
    // Sets without exercise have no group, so they're only listed by set until one is picked
    const hasUnassigned = series.some(
        (s) => s.kind == StepType.Exercise && s.exCat == null,
    );
    const bySerie = groupedSets || hasUnassigned;

    const updateSerieReps = (idx: number, reps: number | null) => {
        onUpdateSerieRepsWeight(idx, "reps", reps ?? 0);
    };

    const updateSerieRepsOld = (idx: number, reps: number | null) => {
        onUpdateSerieRepsWeight(idx, "reps", reps ?? 0);
    };

    const updateSerieWeight = (idx: number, weight: number | null) => {
        onUpdateSerieRepsWeight(idx, "weight", weight ?? 0);
    };

    const updateSerieWeightOld = (idx: number, weight: number | null) => {
        onUpdateSerieRepsWeight(idx, "weight", weight ?? 0);
    };

    // Missing targets show as 0 where editable
    const updateSerieTarget = (
        idx: number,
        field: "repsRef" | "weightRef",
        value: number | null,
    ) => {
        // A zero target is no target, as the watch records it
        onUpdateSerieRepsWeight(idx, field, value || null);
    };

    const onExerciseChange = (idx: number, exerciseOption: ExerciseOption) => {
        onUpdateSerieExercise(idx, exerciseOption.exCat, exerciseOption.exId);
    };

    // The selector of a group changes the exercise of every set in it
    const onExerciseChangeOld = (
        idxs: number[],
        exerciseOption: ExerciseOption,
    ) => {
        idxs.forEach((idx) =>
            onUpdateSerieExercise(
                idx,
                exerciseOption.exCat,
                exerciseOption.exId,
            ),
        );
    };

    const groupedBySerie = () => {
        let serieIdx = 1;
        let firstOfSerie = true;
        return (
            <>
                {[...series]
                    .sort((a, b) => a.idx - b.idx)
                    .map((serie, idx) => {
                        const selected = exercisesCatalog.find(
                            (e) =>
                                e.exCat == serie.exCat && e.exId == serie.exId,
                        );
                        const isFirst = firstOfSerie;
                        const thisSerie = serieIdx;
                        firstOfSerie = serie.kind == StepType.Rest;
                        if (firstOfSerie) {
                            serieIdx += 1;
                        }

                        return (
                            <Fragment key={serie.idx}>
                                {isFirst && (
                                    <thead>
                                        <tr className="divider-bottom">
                                            <th colSpan={2}>
                                                {translate("set_x", [
                                                    thisSerie.toString(),
                                                ])}
                                            </th>
                                        </tr>
                                    </thead>
                                )}

                                <tbody>
                                    <tr>
                                        {!isExerciseSet(serie) && (
                                            <td colSpan={2}>
                                                <div
                                                    style={{
                                                        textAlign: "center",
                                                        paddingTop: "10px",
                                                    }}
                                                >
                                                    <span>
                                                        <small>
                                                            {"" +
                                                                translate(
                                                                    "step_type_" +
                                                                        serie.kind.toLowerCase(),
                                                                ) +
                                                                ": "}
                                                            {formatDuration(
                                                                serie.duration ??
                                                                    0,
                                                            )}
                                                            {serie.durationRef
                                                                ? "/" +
                                                                  formatDuration(
                                                                      serie.durationRef,
                                                                  )
                                                                : null}
                                                        </small>
                                                    </span>
                                                </div>
                                                <div className="divider-bottom activity-sets-rest-divider" />
                                            </td>
                                        )}

                                        {isExerciseSet(serie) && (
                                            <>
                                                <td>
                                                    {!selected &&
                                                        serie.exCat != null && (
                                                            <>
                                                                {exerciseName(
                                                                    serie.exCat,
                                                                    serie.exId,
                                                                )}
                                                            </>
                                                        )}
                                                    {(selected ||
                                                        serie.exCat ==
                                                            null) && (
                                                        <ExerciseField
                                                            selected={selected}
                                                            onChange={(opt) =>
                                                                onExerciseChange(
                                                                    idx,
                                                                    opt,
                                                                )
                                                            }
                                                            sx={{
                                                                width: 300,
                                                                mt: 1,
                                                            }}
                                                        />
                                                    )}
                                                </td>
                                                <td className="activity-sets-values">
                                                    <RepetitionsField
                                                        label="repetitions"
                                                        allowEmpty
                                                        value={serie.reps}
                                                        reference={
                                                            serie.repsRef ??
                                                            (hasTargets
                                                                ? 0
                                                                : null)
                                                        }
                                                        onReferenceChange={
                                                            hasTargets
                                                                ? (e) =>
                                                                      updateSerieTarget(
                                                                          idx,
                                                                          "repsRef",
                                                                          e,
                                                                      )
                                                                : undefined
                                                        }
                                                        sx={{
                                                            width: 100,
                                                            mt: 1,
                                                        }}
                                                        style={{
                                                            marginTop: "5px",
                                                        }}
                                                        onChange={(e) => {
                                                            updateSerieReps(
                                                                idx,
                                                                e,
                                                            );
                                                        }}
                                                    />
                                                    <WeightField
                                                        allowEmpty
                                                        sx={{
                                                            width: 104,
                                                            ml: 1,
                                                            mt: 1,
                                                        }}
                                                        style={{
                                                            marginTop: "5px",
                                                        }}
                                                        value={serie.weight}
                                                        reference={
                                                            serie.weightRef ??
                                                            (hasTargets
                                                                ? 0
                                                                : null)
                                                        }
                                                        onReferenceChange={
                                                            hasTargets
                                                                ? (e) =>
                                                                      updateSerieTarget(
                                                                          idx,
                                                                          "weightRef",
                                                                          e,
                                                                      )
                                                                : undefined
                                                        }
                                                        onChange={(e) => {
                                                            updateSerieWeight(
                                                                idx,
                                                                e,
                                                            );
                                                        }}
                                                    />
                                                    <SetMarks serie={serie} />
                                                </td>
                                            </>
                                        )}
                                    </tr>
                                </tbody>
                            </Fragment>
                        );
                    })}
            </>
        );
    };

    const groupedByExercises = () => {
        const { exercises, groupedSeries } =
            ActivityUtils.groupByExercises(series);
        return (
            <>
                <thead>
                    <tr className="divider-bottom">
                        <th>{translate("exercise")}</th>
                        <th>{translate("series")}</th>
                    </tr>
                </thead>
                <tbody>
                    {exercises.map((exercise) =>
                        groupedSeries[exercise].map(([idxS, serie], idx) => {
                            const selected =
                                idx === 0
                                    ? exercisesCatalog.find(
                                          (e) =>
                                              e.exCat == serie.exCat &&
                                              e.exId == serie.exId,
                                      )
                                    : undefined;
                            return (
                                <tr key={`${exercise}-${idx}`}>
                                    {idx === 0 && (
                                        <td
                                            className="divider-bottom"
                                            rowSpan={
                                                groupedSeries[exercise].length
                                            }
                                        >
                                            {!selected && (
                                                <>
                                                    {exerciseName(
                                                        serie.exCat,
                                                        serie.exId,
                                                    )}
                                                </>
                                            )}
                                            {selected && (
                                                <ExerciseField
                                                    selected={selected}
                                                    onChange={(opt) =>
                                                        onExerciseChangeOld(
                                                            groupedSeries[
                                                                exercise
                                                            ].map(([i]) => i),
                                                            opt,
                                                        )
                                                    }
                                                    sx={{
                                                        width: 300,
                                                    }}
                                                />
                                            )}
                                        </td>
                                    )}

                                    <td
                                        className={[
                                            idx ===
                                            groupedSeries[exercise].length - 1
                                                ? "divider-bottom group-cell-last"
                                                : undefined,
                                            idx === 0
                                                ? "group-cell-first"
                                                : undefined,
                                            "activity-sets-values",
                                        ]
                                            .filter(Boolean)
                                            .join(" ")}
                                    >
                                        <RepetitionsField
                                            label="repetitions"
                                            allowEmpty
                                            value={serie.reps}
                                            reference={
                                                serie.repsRef ??
                                                (hasTargets ? 0 : null)
                                            }
                                            onReferenceChange={
                                                hasTargets
                                                    ? (e) =>
                                                          updateSerieTarget(
                                                              idxS,
                                                              "repsRef",
                                                              e,
                                                          )
                                                    : undefined
                                            }
                                            sx={{ width: 100 }}
                                            style={{ marginTop: "5px" }}
                                            onChange={(e) => {
                                                updateSerieRepsOld(idxS, e);
                                            }}
                                        />
                                        <WeightField
                                            allowEmpty
                                            sx={{ width: 104, ml: 1 }}
                                            style={{ marginTop: "5px" }}
                                            value={serie.weight}
                                            reference={
                                                serie.weightRef ??
                                                (hasTargets ? 0 : null)
                                            }
                                            onReferenceChange={
                                                hasTargets
                                                    ? (e) =>
                                                          updateSerieTarget(
                                                              idxS,
                                                              "weightRef",
                                                              e,
                                                          )
                                                    : undefined
                                            }
                                            onChange={(e) => {
                                                updateSerieWeightOld(idxS, e);
                                            }}
                                        />
                                        <SetMarks serie={serie} />
                                    </td>
                                </tr>
                            );
                        }),
                    )}
                </tbody>
            </>
        );
    };

    return (
        <div className="activity-sets-container">
            {(hasRests || hasUnassigned) && (
                <div
                    style={{
                        display: "flex",
                        justifyContent: "flex-end",
                        width: "100%",
                    }}
                >
                    <Tooltip
                        title={
                            hasUnassigned
                                ? translate("group_by_exercises_unassigned")
                                : ""
                        }
                    >
                        <FormControlLabel
                            disabled={hasUnassigned}
                            control={
                                <Switch
                                    size="small"
                                    checked={!bySerie}
                                    onChange={(e) =>
                                        setGroupedSets(!e.target.checked)
                                    }
                                />
                            }
                            label={translate("group_by_exercises")}
                        />
                    </Tooltip>
                </div>
            )}
            <table>
                <colgroup>
                    <col className="col-310" />
                    <col className="col-240" />
                </colgroup>
                {bySerie && groupedBySerie()}
                {!bySerie && groupedByExercises()}
            </table>
        </div>
    );
}
