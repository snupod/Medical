import { Form, usePage } from '@inertiajs/react';
import { useEffect, useState } from 'react';

import { kamus, type Bahasa } from '../bahasa';
import { authBtnCls } from '../components/AuthShell';
import { Flash, btnSecondary, Field, inputCls } from '../components/Controls';
import AppLayout from '../layouts/AppLayout';
import type { SharedProps } from '../types';

interface Props {
    name: string;
    email: string;
    username: string | null;
}

type Tab = 'profil' | 'preferensi' | 'tampilan';
type Mode = 'terang' | 'gelap' | 'sistem';
type Kepadatan = 'ringkas' | 'nyaman' | 'luas';

function simpanKunci(kunci: string, nilai: string) {
    document.cookie = `${kunci}=${nilai}; path=/; max-age=31536000; SameSite=Lax`;
    try {
        localStorage.setItem(kunci, nilai);
    } catch {
        // Penyimpanan tidak tersedia.
    }
}

function TogglePref({
    label,
    keterangan,
    aktif,
    onAlih,
}: {
    label: string;
    keterangan: string;
    aktif: boolean;
    onAlih: (nilai: boolean) => void;
}) {
    return (
        <div className="flex items-center justify-between gap-4 px-5 py-4">
            <div>
                <p className="text-sm font-medium">{label}</p>
                <p className="mt-0.5 text-sm text-stone-500">{keterangan}</p>
            </div>
            <button
                type="button"
                role="switch"
                aria-checked={aktif}
                aria-label={label}
                onClick={() => onAlih(!aktif)}
                className={`relative h-6 w-11 shrink-0 cursor-pointer rounded-full transition-colors ${
                    aktif ? 'bg-teal-600' : 'bg-stone-300 dark:bg-stone-700'
                }`}
            >
                <span
                    className={`absolute top-0.5 size-5 rounded-full bg-white shadow transition-all ${aktif ? 'left-[22px]' : 'left-0.5'}`}
                />
            </button>
        </div>
    );
}

export default function Settings({ name, email, username }: Props) {
    const [tab, setTab] = useState<Tab>('profil');

    // Preferensi notifikasi (tersimpan lokal per perangkat sampai backend notifikasi ada).
    const [notifEmail, setNotifEmail] = useState(true);
    const [notifAplikasi, setNotifAplikasi] = useState(true);

    // Tampilan: nilai awal dari cookie tampilan (prop server), sama dengan panel Sesuaikan.
    const { tampilan } = usePage<SharedProps>().props;
    const [mode, setMode] = useState<Mode>(tampilan.tema);
    const [aksen, setAksen] = useState(tampilan.aksen);
    const [kepadatan, setKepadatan] = useState<Kepadatan>(tampilan.kepadatan);
    const [bahasaUi, setBahasaUi] = useState<Bahasa>(tampilan.bahasa);
    const s = kamus[bahasaUi];

    const TAB: { id: Tab; label: string }[] = [
        { id: 'profil', label: s.tabProfil },
        { id: 'preferensi', label: s.tabPreferensi },
        { id: 'tampilan', label: s.tabTampilan },
    ];

    const WARNA = [
        { id: 'emerald', label: s.warnaEmerald, warna: '#059669' },
        { id: 'biru', label: s.warnaBiru, warna: '#2563eb' },
        { id: 'ungu', label: s.warnaUngu, warna: '#7c3aed' },
        { id: 'rose', label: s.warnaRose, warna: '#e11d48' },
        { id: 'oranye', label: s.warnaOranye, warna: '#ea580c' },
        { id: 'slate', label: s.warnaSlate, warna: '#64748b' },
    ];

    useEffect(() => {
        if (localStorage.getItem('pref-notif-email') === 'tidak') setNotifEmail(false);
        if (localStorage.getItem('pref-notif-aplikasi') === 'tidak') setNotifAplikasi(false);
    }, []);

    const pilihMode = (nilai: Mode) => {
        setMode(nilai);
        const gelapBaru =
            nilai === 'gelap'
                ? true
                : nilai === 'sistem'
                  ? window.matchMedia('(prefers-color-scheme: dark)').matches
                  : false;
        document.documentElement.classList.toggle('dark', gelapBaru);
        simpanKunci('tema', nilai);
    };

    const pilihAksen = (nilai: string) => {
        setAksen(nilai);
        document.documentElement.dataset.accent = nilai;
        simpanKunci('aksen', nilai);
    };

    const pilihBahasa = (nilai: Bahasa) => {
        setBahasaUi(nilai);
        document.documentElement.lang = nilai;
        simpanKunci('bahasa', nilai);
    };

    const pilihKepadatan = (nilai: Kepadatan) => {
        setKepadatan(nilai);
        document.documentElement.dataset.density = nilai;
        simpanKunci('kepadatan', nilai);
    };

    const kelasOpsi = (aktif: boolean) =>
        `flex cursor-pointer flex-col items-center justify-center gap-1.5 rounded-lg border px-2 py-2.5 text-xs ${
            aktif
                ? 'border-teal-600 bg-teal-50 font-medium text-teal-800 dark:border-teal-400 dark:bg-teal-900/30 dark:text-teal-200'
                : 'border-stone-200 text-stone-600 hover:bg-stone-50 dark:border-stone-700 dark:text-stone-300 dark:hover:bg-stone-800'
        }`;

    return (
        <AppLayout>
            <h1 className="mt-2 text-2xl font-bold">{s.pengaturan}</h1>
            <p className="mt-1 text-sm text-stone-500">{s.pengaturanSubjudul}</p>

            <div
                className="mt-5 inline-flex rounded-lg bg-stone-200/70 p-1 dark:bg-stone-800"
                role="tablist"
                aria-label={s.pengaturan}
            >
                {TAB.map((t) => (
                    <button
                        key={t.id}
                        type="button"
                        role="tab"
                        aria-selected={tab === t.id}
                        onClick={() => setTab(t.id)}
                        className={`cursor-pointer rounded-md px-4 py-1.5 text-sm ${
                            tab === t.id
                                ? 'bg-white font-medium shadow-sm dark:bg-stone-900'
                                : 'text-stone-500 hover:text-stone-800 dark:text-stone-400 dark:hover:text-stone-100'
                        }`}
                    >
                        {t.label}
                    </button>
                ))}
            </div>

            <div className="mt-5">
                <Flash />
            </div>

            {tab === 'profil' ? (
                <section className="mt-2 rounded-xl border border-stone-200 bg-white p-5 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                    <h2 className="font-semibold">{s.tabProfil}</h2>
                    <p className="mt-0.5 text-sm text-stone-500">{s.profilPerbarui}</p>
                    <Form action="/profil" method="post" className="mt-5 grid max-w-xl gap-4">
                        {({ errors, processing }) => (
                            <>
                                <Field label={s.namaLengkap} error={errors.name}>
                                    <input name="name" required defaultValue={name} className={inputCls} />
                                </Field>
                                <Field label={s.namaPengguna} error={errors.username} hint={s.namaPenggunaHint}>
                                    <input name="username" defaultValue={username ?? ''} className={inputCls} />
                                </Field>
                                <Field label={s.email} error={errors.email}>
                                    <input
                                        name="email"
                                        type="email"
                                        required
                                        defaultValue={email}
                                        className={inputCls}
                                    />
                                </Field>
                                <div className="flex gap-2">
                                    <button type="submit" className={authBtnCls} disabled={processing}>
                                        {processing ? s.menyimpan : s.simpanPerubahan}
                                    </button>
                                </div>
                            </>
                        )}
                    </Form>
                    <p className="mt-4 text-sm text-stone-500">
                        {s.lupaSandiTanya}{' '}
                        <a
                            href="/forgot-password"
                            className="font-medium text-teal-700 hover:underline dark:text-teal-300"
                        >
                            {s.aturUlangEmail}
                        </a>
                    </p>
                </section>
            ) : null}

            {tab === 'preferensi' ? (
                <section className="mt-2 max-w-2xl divide-y divide-stone-100 rounded-xl border border-stone-200 bg-white shadow-sm dark:divide-stone-800 dark:border-stone-800 dark:bg-stone-900">
                    <div className="px-5 pt-5">
                        <h2 className="font-semibold">{s.tabPreferensi}</h2>
                        <p className="mt-0.5 text-sm text-stone-500">{s.prefSub}</p>
                    </div>
                    <TogglePref
                        label={s.notifEmail}
                        keterangan={s.notifEmailKet}
                        aktif={notifEmail}
                        onAlih={(nilai) => {
                            setNotifEmail(nilai);
                            simpanKunci('pref-notif-email', nilai ? 'ya' : 'tidak');
                        }}
                    />
                    <TogglePref
                        label={s.notifAplikasi}
                        keterangan={s.notifAplikasiKet}
                        aktif={notifAplikasi}
                        onAlih={(nilai) => {
                            setNotifAplikasi(nilai);
                            simpanKunci('pref-notif-aplikasi', nilai ? 'ya' : 'tidak');
                        }}
                    />
                </section>
            ) : null}

            {tab === 'tampilan' ? (
                <section className="mt-2 max-w-2xl rounded-xl border border-stone-200 bg-white p-5 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                    <h2 className="font-semibold">{s.tabTampilan}</h2>
                    <p className="mt-0.5 text-sm text-stone-500">{s.tampilanSub}</p>

                    <h3 className="mt-5 text-sm font-semibold">{s.bahasa}</h3>
                    <div className="mt-2 grid max-w-md grid-cols-2 gap-2">
                        {(
                            [
                                { id: 'id', label: 'Indonesia' },
                                { id: 'en', label: 'English' },
                            ] as { id: Bahasa; label: string }[]
                        ).map((pilihan) => (
                            <button
                                key={pilihan.id}
                                type="button"
                                onClick={() => pilihBahasa(pilihan.id)}
                                aria-pressed={bahasaUi === pilihan.id}
                                className={kelasOpsi(bahasaUi === pilihan.id)}
                            >
                                {pilihan.label}
                            </button>
                        ))}
                    </div>

                    <h3 className="mt-5 text-sm font-semibold">{s.tema}</h3>
                    <div className="mt-2 grid max-w-md grid-cols-3 gap-2">
                        {(
                            [
                                { id: 'terang', label: s.terang },
                                { id: 'gelap', label: s.gelap },
                                { id: 'sistem', label: s.sistem },
                            ] as { id: Mode; label: string }[]
                        ).map((pilihan) => (
                            <button
                                key={pilihan.id}
                                type="button"
                                onClick={() => pilihMode(pilihan.id)}
                                aria-pressed={mode === pilihan.id}
                                className={kelasOpsi(mode === pilihan.id)}
                            >
                                {pilihan.label}
                            </button>
                        ))}
                    </div>

                    <h3 className="mt-5 text-sm font-semibold">{s.warna}</h3>
                    <div className="mt-2 grid max-w-md grid-cols-3 gap-2">
                        {WARNA.map((pilihan) => (
                            <button
                                key={pilihan.id}
                                type="button"
                                onClick={() => pilihAksen(pilihan.id)}
                                aria-pressed={aksen === pilihan.id}
                                className={kelasOpsi(aksen === pilihan.id)}
                            >
                                <span className="size-5 rounded-full" style={{ backgroundColor: pilihan.warna }} />
                                {pilihan.label}
                            </button>
                        ))}
                    </div>

                    <h3 className="mt-5 text-sm font-semibold">{s.kepadatan}</h3>
                    <div className="mt-2 grid max-w-md grid-cols-3 gap-2">
                        {(
                            [
                                { id: 'ringkas', label: s.ringkas },
                                { id: 'nyaman', label: s.nyaman },
                                { id: 'luas', label: s.luas },
                            ] as { id: Kepadatan; label: string }[]
                        ).map((pilihan) => (
                            <button
                                key={pilihan.id}
                                type="button"
                                onClick={() => pilihKepadatan(pilihan.id)}
                                aria-pressed={kepadatan === pilihan.id}
                                className={kelasOpsi(kepadatan === pilihan.id)}
                            >
                                {pilihan.label}
                            </button>
                        ))}
                    </div>

                    <p className="mt-5 text-sm text-stone-500">{s.tampilanCatatan}</p>
                    <button type="button" className={`${btnSecondary} mt-3`} onClick={() => setTab('profil')}>
                        {s.kembaliProfil}
                    </button>
                </section>
            ) : null}
        </AppLayout>
    );
}
