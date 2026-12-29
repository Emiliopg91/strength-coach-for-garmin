import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { LeafStep, WorkoutUtils } from "@/utils/WorkoutUtils";
import AddCircleOutlineRoundedIcon from "@mui/icons-material/AddCircleOutlineRounded";
import ClearIcon from "@mui/icons-material/Clear";
import { IconButton, Tooltip } from "@mui/material";
import { useContext } from "react";
import { SetControls } from "./SetControls";

type Props = {
    sets: LeafStep[];
    /** Load each percentage resolves to, null for the sets without one */
    previews: (string | null)[];
    notesPlaceholder: string | undefined;
    generatedNotes: boolean;
    /** Rest after each set */
    rest: React.ReactNode;
    onChange: (sets: LeafStep[]) => void;
};

/** Sets of a warm-up, a row each, under the rest they share. */
export function WarmupSets({
    sets,
    previews,
    notesPlaceholder,
    generatedNotes,
    rest,
    onChange,
}: Props) {
    const { translate } = useContext(I18nSettingsContext);

    return (
        <div className="warmup-sets">
            <div className="step-leaf-fields">
                {rest}
                <Tooltip title={translate("add_warmup_set")}>
                    <IconButton
                        size="small"
                        className="warmup-set-add"
                        onClick={() =>
                            onChange([
                                ...sets,
                                WorkoutUtils.nextSet(sets[sets.length - 1]),
                            ])
                        }
                    >
                        <AddCircleOutlineRoundedIcon fontSize="small" />
                    </IconButton>
                </Tooltip>
            </div>
            {sets.map((set, idx) => (
                <div key={idx} className="step-leaf-fields warmup-set">
                    <span className="warmup-set-number">{idx + 1}</span>
                    <SetControls
                        set={set}
                        percentPreview={previews[idx]}
                        notesPlaceholder={notesPlaceholder}
                        generatedNotes={generatedNotes}
                        onChange={(next) =>
                            onChange(sets.map((s, i) => (i == idx ? next : s)))
                        }
                    />
                    <Tooltip title={translate("delete")}>
                        <span>
                            <IconButton
                                size="small"
                                color="error"
                                disabled={sets.length <= 1}
                                onClick={() =>
                                    onChange(sets.filter((_, i) => i != idx))
                                }
                            >
                                <ClearIcon fontSize="small" />
                            </IconButton>
                        </span>
                    </Tooltip>
                </div>
            ))}
        </div>
    );
}
