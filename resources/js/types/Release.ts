export interface Release {
    id: number;
    artist: string;
    title: string;
    medium: string | null;
    genre: string | null;
    style: string | null;
    label: string | null;
    released: string | null;
    year: number | null;
}
