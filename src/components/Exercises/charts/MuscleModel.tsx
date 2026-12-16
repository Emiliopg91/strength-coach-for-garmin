import { JSX, MouseEvent, useContext } from "react";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { Gender } from "@/utils/backend/models";
import Body, { ExtendedBodyPart, Slug } from "@mjcdev/react-body-highlighter";

/// Muscles are named after the regions of the model. Painted red the primary muscles and yellow the secondary ones, or the muscles of each of
/// `levels` with the color of the same index of `colors`
type Muscles =
    | { primary: string[]; secondary: string[]; levels?: never; colors?: never }
    | {
          levels: string[][];
          colors: string[];
          primary?: never;
          secondary?: never;
      };

type Props = Muscles & {
    /// Each model is 200 * scale px wide and 400 * scale px tall
    scale?: number;
    /// Region under the pointer, undefined when it leaves them. Makes the model react to the pointer
    onHover?: (region: string | undefined, event: MouseEvent) => void;
};

export function MuscleModel({
    primary,
    secondary,
    levels,
    colors = COLORS,
    scale = SCALE,
    onHover,
}: Props): JSX.Element {
    const { settings } = useContext(I18nSettingsContext);
    // Muscles of each intensity, lowest first
    const byIntensity = levels ?? [secondary, primary];
    // A muscle in several intensities takes the highest one, so one both primary and secondary shows
    // as primary
    const intensities = new Map<string, number>();
    byIntensity.forEach((muscles, i) => {
        for (const muscle of muscles) {
            intensities.set(muscle, i + 1);
        }
    });
    const data: ExtendedBodyPart[] = [...intensities].map(
        ([muscle, intensity]) => ({ slug: muscle as Slug, intensity }),
    );

    // The library has no prop to disable the pointer cursor and click handling of its paths, nor
    // hover events: its paths carry the region slug as id
    // Takes out the empty side margins of the model
    const style = {
        margin: `0 ${-SIDE_MARGIN * scale}px`,
        pointerEvents: onHover ? undefined : ("none" as const),
    };
    const onMouseMove = onHover
        ? (event: MouseEvent) => {
              onHover((event.target as Element).closest("path")?.id, event);
          }
        : undefined;
    const onMouseLeave = onHover
        ? (event: MouseEvent) => onHover(undefined, event)
        : undefined;

    return (
        <>
            {(["front", "back"] as const).map((side) => (
                <div
                    key={side}
                    style={style}
                    onMouseMove={onMouseMove}
                    onMouseLeave={onMouseLeave}
                >
                    <Body
                        data={data}
                        colors={colors}
                        scale={scale}
                        side={side}
                        gender={
                            settings.gender == Gender.Female ? "female" : "male"
                        }
                    />
                </div>
            ))}
        </>
    );
}

// Each model is 200 * SCALE px wide and keeps its 1:2 ratio
const SCALE = 0.575;
// Empty side margin of the model at scale 1: at the default scale, each model is left 100px wide
const SIDE_MARGIN = 12;
// Secondary and primary muscles
const COLORS = ["yellow", "red"];
