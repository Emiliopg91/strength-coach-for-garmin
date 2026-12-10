import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { ActivityStepDto, StepType } from "@/utils/backend/models";
import { Fragment, useContext, useState } from "react";
import { FormControlLabel, Switch, Tooltip } from "@mui/material";
import EmojiEventsIcon from "@mui/icons-material/EmojiEvents";
import { AppContext, ExerciseOption } from "@/context/AppContext";
import { ExerciseField } from "@/components/Fields/ExerciseField";
import { RepetitionsField } from "@/components/Fields/RepetitionsField";
import { WeightField } from "@/components/Fields/WeightField";
import { ActivityUtils } from "@/utils/ActivityUtils";

type Props = {
    series: ActivityStepDto[];
    onUpdateSerieRepsWeight: (
        idx: number,
        field: "reps" | "weight" | "reps_ref" | "weight_ref",
        value: number | null,
    ) => void;
    onUpdateSerieExercise: (idx: number, category: number, id: number) => void;
};

// Working sets, including those of free sessions whose exercise the watch didn't recognize
const isExerciseSet = (serie: ActivityStepDto) =>
    serie.ex_cat != null || serie.kind == StepType.Exercise;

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
        series.some((s) => s.reps_ref != null || s.weight_ref != null),
    );

    const [groupedSets, setGroupedSets] = useState(false);
    // Sets without exercise have no group, so they're only listed by set until one is picked
    const hasUnassigned = series.some(
        (s) => s.kind == StepType.Exercise && s.ex_cat == null,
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
        field: "reps_ref" | "weight_ref",
        value: number | null,
    ) => {
        // A zero target is no target, as the watch records it
        onUpdateSerieRepsWeight(idx, field, value || null);
    };

    const onExerciseChange = (idx: number, exerciseOption: ExerciseOption) => {
        onUpdateSerieExercise(idx, exerciseOption.ex_cat, exerciseOption.ex_id);
    };

    // The selector of a group changes the exercise of every set in it
    const onExerciseChangeOld = (
        idxs: number[],
        exerciseOption: ExerciseOption,
    ) => {
        idxs.forEach((idx) =>
            onUpdateSerieExercise(
                idx,
                exerciseOption.ex_cat,
                exerciseOption.ex_id,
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
                                e.ex_cat == serie.ex_cat &&
                                e.ex_id == serie.ex_id,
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
                                                            {serie.duration_ref
                                                                ? "/" +
                                                                  formatDuration(
                                                                      serie.duration_ref,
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
                                                        serie.ex_cat !=
                                                            null && (
                                                            <>
                                                                {exerciseName(
                                                                    serie.ex_cat,
                                                                    serie.ex_id,
                                                                )}
                                                            </>
                                                        )}
                                                    {(selected ||
                                                        serie.ex_cat ==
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
                                                            serie.reps_ref ??
                                                            (hasTargets
                                                                ? 0
                                                                : null)
                                                        }
                                                        onReferenceChange={
                                                            hasTargets
                                                                ? (e) =>
                                                                      updateSerieTarget(
                                                                          idx,
                                                                          "reps_ref",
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
                                                            serie.weight_ref ??
                                                            (hasTargets
                                                                ? 0
                                                                : null)
                                                        }
                                                        onReferenceChange={
                                                            hasTargets
                                                                ? (e) =>
                                                                      updateSerieTarget(
                                                                          idx,
                                                                          "weight_ref",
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
                                                    {serie.pr && (
                                                        <EmojiEventsIcon
                                                            fontSize="small"
                                                            className="trophy-icon activity-list-trophy"
                                                        />
                                                    )}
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
                                              e.ex_cat == serie.ex_cat &&
                                              e.ex_id == serie.ex_id,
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
                                                        serie.ex_cat,
                                                        serie.ex_id,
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
                                                serie.reps_ref ??
                                                (hasTargets ? 0 : null)
                                            }
                                            onReferenceChange={
                                                hasTargets
                                                    ? (e) =>
                                                          updateSerieTarget(
                                                              idxS,
                                                              "reps_ref",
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
                                                serie.weight_ref ??
                                                (hasTargets ? 0 : null)
                                            }
                                            onReferenceChange={
                                                hasTargets
                                                    ? (e) =>
                                                          updateSerieTarget(
                                                              idxS,
                                                              "weight_ref",
                                                              e,
                                                          )
                                                    : undefined
                                            }
                                            onChange={(e) => {
                                                updateSerieWeightOld(idxS, e);
                                            }}
                                        />
                                        {serie.pr && (
                                            <EmojiEventsIcon
                                                className="trophy-icon activity-list-trophy"
                                                style={{ marginTop: "15px" }}
                                            />
                                        )}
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
