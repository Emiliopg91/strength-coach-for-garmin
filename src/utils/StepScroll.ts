/**
 * Keeps a moved workout step in view, and flashes it. The steps are rendered keyed by position, so after a move the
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
     * Once the move is drawn, scrolls the closest scrolling ancestor of `step` so the step sits at
     * the top of the view, as far as the content allows, and flashes it. The top of the view is
     * below the bar marked with `data-sticky-header`, if the container pins one.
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

            // Always to the top of the view, so the moved step is where the eye expects it
            const delta = box.top - top - StepScroll.MARGIN;
            if (delta != 0) {
                container.scrollBy({ top: delta, behavior: "smooth" });
            }
            StepScroll.flash(element);
        });
    }

    /**
     * Brief tint and ring of the primary color over `element`, fading back to how it was, so the
     * eye follows the moved step. Skipped for those who ask for reduced motion.
     */
    private static flash(element: HTMLElement) {
        if (window.matchMedia("(prefers-reduced-motion: reduce)").matches) {
            return;
        }
        const tint =
            "color-mix(in srgb, var(--primary-color) 30%, transparent)";
        const ring = "inset 0 0 0 2px var(--primary-color)";
        const { backgroundColor, boxShadow } = getComputedStyle(element);
        element.animate(
            [
                { backgroundColor: tint, boxShadow: ring },
                { backgroundColor, boxShadow },
            ],
            { duration: 700, easing: "ease-out" },
        );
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
