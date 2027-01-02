import { reactive } from 'vue';

const requested = new Set<string>();
const available = reactive(new Set<string>());

/**
 * The uploaded photo, or else the person's Gravatar once it has loaded. Until then, and for people
 * without one, this is `undefined` and the avatar shows initials.
 */
export function avatarSrc(person: { avatar_url: string | null; gravatar_url?: string }): string | undefined {
    if (person.avatar_url) return person.avatar_url;

    const url = person.gravatar_url;
    if (!url) return undefined;

    if (!requested.has(url) && typeof Image !== 'undefined') {
        requested.add(url);
        const image = new Image();
        image.onload = () => available.add(url);
        image.src = url;
    }
    return available.has(url) ? url : undefined;
}
