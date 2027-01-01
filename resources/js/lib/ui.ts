/** Every expand/collapse control points its chevron down, and flips it while `aria-expanded` is true. */
export const disclosureButton = {
    class: 'group',
    ui: {
        leadingIcon: 'transition-transform duration-200 group-aria-expanded:rotate-180',
        trailingIcon: 'transition-transform duration-200 group-aria-expanded:rotate-180',
    },
};
