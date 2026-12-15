// Bentuk prop bersama dari HandleInertiaRequests (src/http/middleware/handle_inertia_requests.rs).

export interface AuthUser {
    id: number;
    name: string;
    username: string | null;
    email: string;
    roles: string[];
}

export interface Fasilitas {
    kode: string;
    nama: string;
    jenis: string;
    jenis_label: string;
    supports_inap: boolean;
    modul: string[];
}

export interface WebSettingShared {
    nama: string | null;
    kode_klinik: string | null;
    kode_group_klinik: string | null;
    alamat: string | null;
    profile_image: string | null;
    is_bpjs_active: boolean;
    is_satusehat_active: boolean;
    is_gudangutama_active: boolean;
}

export interface Flash {
    success: string | null;
    error: string | null;
    nomor_antrian: string | null;
    no_rm: string | null;
    tanggal_daftar: string | null;
    poli_nama: string | null;
    dokter_nama: string | null;
}

/** Preferensi tampilan permanen dari cookie (panel Sesuaikan), dibaca server. */
export interface Tampilan {
    tema: 'terang' | 'gelap' | 'sistem';
    aksen: string;
    kepadatan: 'ringkas' | 'nyaman' | 'luas';
    tataLetak: 'sidebar' | 'mini' | 'compact' | 'floating' | 'topnav' | 'hybrid';
    kontainer: 'penuh' | 'terbatas';
    bahasa: 'id' | 'en';
    /** Grup sidebar yang tertutup, dipisah `-` (mis. `master-dataumum`), kosong = semua terbuka. */
    grup: string;
}

export interface SharedProps extends Record<string, unknown> {
    name: string;
    status: string | null;
    auth: {
        user: AuthUser | null;
        permissions: string[];
    };
    fasilitas: Fasilitas | null;
    web_setting: WebSettingShared | null;
    flash: Flash;
    sidebarOpen: boolean;
    tampilan: Tampilan;
    errors: Record<string, string>;
}

/** Satu halaman paginasi bentuk Laravel (`polis` pada master poli). */
export interface Paged<T> {
    data: T[];
    current_page: number;
    last_page: number;
    total: number;
    links?: { url: string | null; label: string; active: boolean }[];
}
