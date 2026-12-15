/**
 * Keeps a moved workout step in view. The steps are rendered keyed by position, so after a move the
 * step is drawn by another component: each one registers its element under the step it draws, and
 * the step objects keep their identity when swapped.
 */
export class StepScroll {
    private static elements = new WeakMap<object, HTMLElement>();

    /** Ref callback of the element drawing `step`. */
    public static register(step: object, element: HTMLElement | null) {
        if (element) {
            StepScroll.elements.set(step, element);
        }
    }

    /** Room left between the top of the view and a step scrolled to it, in pixels. */
    private static MARGIN = 8;

    /**
     * Once the move is drawn, scrolls the closest scrolling ancestor of `step` so its top is in view,
     * if it went out of it: right below the top of the view when it went above, and to the bottom,
     * or the top if it doesn't fit, when it went below. The top of the view is below the bar marked
     * with `data-sticky-header`, if the container pins one.
     */
    public static revealAfterMove(step: object) {
        requestAnimationFrame(() => {
            const element = StepScroll.elements.get(step);
            const container = element && StepScroll.scrollingAncestor(element);
            if (!element || !container) {
                return;
            }

            const view = container.getBoundingClientRect();
            const header = container.querySelector("[data-sticky-header]");
            const top = Math.max(
                view.top,
                header?.getBoundingClientRect().bottom ?? view.top,
            );
            const box = element.getBoundingClientRect();

            let delta = 0;
            if (box.top < top) {
                delta = box.top - top - StepScroll.MARGIN;
            } else if (box.top > view.bottom - 1) {
                delta =
                    box.height <= view.bottom - top
                        ? box.bottom - view.bottom + StepScroll.MARGIN
                        : box.top - top - StepScroll.MARGIN;
            }
            if (delta != 0) {
                container.scrollBy({ top: delta, behavior: "smooth" });
            }
        });
    }

    private static scrollingAncestor(element: HTMLElement): HTMLElement | null {
        for (
            let node = element.parentElement;
            node;
            node = node.parentElement
        ) {
            const overflow = getComputedStyle(node).overflowY;
            if (
                (overflow == "auto" || overflow == "scroll") &&
                node.scrollHeight > node.clientHeight
            ) {
                return node;
            }
        }
        return document.scrollingElement as HTMLElement | null;
    }
}
