import { KeyboardEvent } from "react";

/** Props of a table row that opens its details, with the pointer or with Enter or Space when focused. */
export function openableRow(onOpen: () => void) {
    return {
        tabIndex: 0,
        onClick: onOpen,
        onKeyDown: (event: KeyboardEvent) => {
            // Not the keys of the buttons and menus within the row
            if (
                event.target === event.currentTarget &&
                (event.key === "Enter" || event.key === " ")
            ) {
                event.preventDefault();
                onOpen();
            }
        },
    };
}
