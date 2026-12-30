import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import MoreVertIcon from "@mui/icons-material/MoreVert";
import { IconButton, ListItemText, Menu, MenuItem } from "@mui/material";
import { useContext, useState } from "react";

type Props = {
    /** Without it, the meal has no food to copy */
    onCopyTo?: () => void;
    onCopyFrom: () => void;
    /** Without it, the meal has nothing to make a meal of the user of */
    onSave?: () => void;
};

/** What can be done with a meal of a day besides adding food to it. */
export function MealActionsMenu({ onCopyTo, onCopyFrom, onSave }: Props) {
    const { translate } = useContext(I18nSettingsContext);
    const [anchor, setAnchor] = useState<HTMLElement | null>(null);
    const options = [
        { label: "copy_food_to", action: onCopyTo },
        { label: "copy_food_from", action: onCopyFrom },
        { label: "save_as_custom_meal", action: onSave },
    ];

    return (
        <>
            <IconButton
                size="small"
                title={translate("actions")}
                aria-label={translate("actions")}
                aria-haspopup="menu"
                onClick={(e) => setAnchor(e.currentTarget)}
            >
                <MoreVertIcon fontSize="small" />
            </IconButton>
            <Menu
                anchorEl={anchor}
                open={Boolean(anchor)}
                onClose={() => setAnchor(null)}
                anchorOrigin={{ vertical: "bottom", horizontal: "right" }}
                transformOrigin={{ vertical: "top", horizontal: "right" }}
            >
                {options.map(
                    ({ label, action }) =>
                        action && (
                            <MenuItem
                                key={label}
                                onClick={() => {
                                    setAnchor(null);
                                    action();
                                }}
                            >
                                <ListItemText>{translate(label)}</ListItemText>
                            </MenuItem>
                        ),
                )}
            </Menu>
        </>
    );
}
