/** CSS width of an input as wide as its text, with an extra pixel for the caret after the last digit. */
export const textWidth = (text: string) =>
    `calc(${Math.max(text.length, 1)}ch + 1px)`;
