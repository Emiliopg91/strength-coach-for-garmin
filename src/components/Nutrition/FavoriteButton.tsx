import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import StarIcon from "@mui/icons-material/Star";
import StarBorderIcon from "@mui/icons-material/StarBorder";
import { IconButton } from "@mui/material";
import { useContext } from "react";

/** The star of a food or of a meal in a list, to mark it as a favorite. */
export function FavoriteButton({
    favorite,
    onChange,
}: {
    favorite: boolean;
    onChange: (favorite: boolean) => void;
}) {
    const { translate } = useContext(I18nSettingsContext);
    const label = translate(favorite ? "remove_favorite" : "add_favorite");
    return (
        <IconButton
            size="small"
            className={favorite ? "food-favorite" : ""}
            title={label}
            aria-label={label}
            onClick={(e) => {
                // Not to choose it too
                e.stopPropagation();
                onChange(!favorite);
            }}
        >
            {favorite ? (
                <StarIcon fontSize="small" />
            ) : (
                <StarBorderIcon fontSize="small" />
            )}
        </IconButton>
    );
}
