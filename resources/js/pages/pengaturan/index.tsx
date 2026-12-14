import { usePage } from '@inertiajs/react';
import { useEffect, useState } from 'react';

import { isi, kamus } from '../../bahasa';

import { btnDanger, btnPrimary, btnSecondary, Field, Flash, inputCls, ModalHapus } from '../../components/Controls';
import AppLayout from '../../layouts/AppLayout';
import type { SharedProps } from '../../types';

interface Identitas {
    nama: string | null;
    alamat: string | null;
    kode_klinik: string | null;
    kode_group_klinik: string | null;
    no_telp: string | null;
    video_youtube: string | null;
    profile_image: string | null;
    is_bpjs_active: boolean;
    is_satusehat_active: boolean;
    is_gudangutama_active: boolean;
    token_monitor?: string | null;
}

interface Bpjs {
    KPFK: string;
    CONSID: string;
    USERNAME: string;
    PASSWORD: string;
    SECRET_KEY: string;
    USER_KEY: string;
    user_mjkn: string | null;
    password_mjkn: string | null;
    kedeputian_wilayah: string | null;
    kantor_cabang: string | null;
}

interface Sehat {
    org_id: string;
    client_id: string;
    client_secret: string;
}

interface DatabaseLuar {
    id: number;
    name: string | null;
    host: string | null;
    database: string;
    username: string | null;
    port: number | null;
    active: boolean;
}

interface KeadaanToggle {
    is_bpjs_active: boolean;
    is_satusehat_active: boolean;
    is_gudangutama_active: boolean;
}

interface GalatApi {
    pesan: string;
    bidang: Record<string, string[]>;
}

function tokenCsrf(): string | null {
    const cocok = document.cookie.match(/(?:^|;\s*)XSRF-TOKEN=([^;]+)/);
    return cocok ? decodeURIComponent(cocok[1]) : null;
}

async function api<T>(url: string, badan?: unknown, formData = false): Promise<T> {
    const respons = await fetch(url, {
        method: 'POST',
        credentials: 'same-origin',
        headers: {
            Accept: 'application/json',
            'X-XSRF-TOKEN': tokenCsrf() ?? '',
            ...(badan && !formData ? { 'Content-Type': 'application/json' } : {}),
        },
        body: badan === undefined ? undefined : formData ? (badan as FormData) : JSON.stringify(badan),
    });
    const isi = (await respons.json().catch(() => ({}))) as {
        message?: string;
        errors?: Record<string, string[]>;
    };
    if (!respons.ok) {
        const galat: GalatApi = {
            pesan: isi.message ?? `Permintaan gagal (${respons.status}).`,
            bidang: isi.errors ?? {},
        };
        throw galat;
    }
    return isi as T;
}

async function apiGet<T>(url: string): Promise<T> {
    const respons = await fetch(url, {
        credentials: 'same-origin',
        headers: { Accept: 'application/json', 'X-XSRF-TOKEN': tokenCsrf() ?? '' },
    });
    const isi = (await respons.json().catch(() => ({}))) as { message?: string; errors?: Record<string, string[]> };
    if (!respons.ok) {
        const galat: GalatApi = {
            pesan: isi.message ?? `Permintaan gagal (${respons.status}).`,
            bidang: isi.errors ?? {},
        };
        throw galat;
    }
    return isi as T;
}

function DaftarGalat({ galat }: { galat: GalatApi | null }) {
    if (!galat) return null;
    return (
        <div role="alert" className="rounded-md border border-red-200 bg-red-50 px-4 py-3 text-sm text-red-800">
            <p className="font-medium">{galat.pesan}</p>
            {Object.entries(galat.bidang).map(([bidang, pesan]) => (
                <p key={bidang} className="mt-1">
                    {bidang}: {pesan.join(', ')}
                </p>
            ))}
        </div>
    );
}

export default function Pengaturan() {
    const bahasa = usePage<SharedProps>().props.tampilan.bahasa;
    const s = kamus[bahasa];
    const [sibuk, setSibuk] = useState(false);
    const [galat, setGalat] = useState<GalatApi | null>(null);
    const [pesan, setPesan] = useState<string | null>(null);

    const [identitas, setIdentitas] = useState<Identitas | null>(null);
    const [bpjs, setBpjs] = useState<Bpjs | null>(null);
    const [sehat, setSehat] = useState<Sehat | null>(null);
    const [databases, setDatabases] = useState<DatabaseLuar[]>([]);
    const [gudangDipilih, setGudangDipilih] = useState('');
    const [konfirmasiToken, setKonfirmasiToken] = useState(false);
    const [tersalin, setTersalin] = useState(false);

    const jalankan = async (aksi: () => Promise<string>) => {
        setSibuk(true);
        setGalat(null);
        setPesan(null);
        try {
            setPesan(await aksi());
        } catch (e) {
            setGalat(e as GalatApi);
        } finally {
            setSibuk(false);
        }
    };

    useEffect(() => {
        void (async () => {
            try {
                const [show, toggle] = await Promise.all([
                    apiGet<{
                        data: {
                            setting: Identitas | null;
                            set_bpjs: Bpjs | null;
                            set_sehat: Sehat | null;
                            external_databases: DatabaseLuar[];
                        };
                    }>('/api/web-settings/show'),
                    apiGet<{ data: KeadaanToggle }>('/api/web-settings/toggle-states'),
                ]);
                setIdentitas(
                    show.data.setting ?? {
                        nama: null,
                        alamat: null,
                        kode_klinik: null,
                        kode_group_klinik: null,
                        no_telp: null,
                        video_youtube: null,
                        profile_image: null,
                        ...toggle.data,
                    },
                );
                setBpjs(show.data.set_bpjs);
                setSehat(show.data.set_sehat);
                setDatabases(show.data.external_databases);
            } catch (e) {
                setGalat(e as GalatApi);
            }
        })();
    }, []);

    const simpanIdentitas = () =>
        jalankan(async () => {
            if (!identitas) return '';
            const form = new FormData();
            form.set('nama', identitas.nama ?? '');
            form.set('alamat', identitas.alamat ?? '');
            form.set('kode_klinik', identitas.kode_klinik ?? '');
            if (identitas.kode_group_klinik) form.set('kode_group_klinik', identitas.kode_group_klinik);
            if (identitas.no_telp) form.set('no_telp', identitas.no_telp);
            if (identitas.video_youtube) form.set('video_youtube', identitas.video_youtube);
            const berkas = (document.getElementById('logo') as HTMLInputElement | null)?.files?.[0];
            if (berkas) form.set('profile_image', berkas);
            const balasan = await api<{ message: string; data: Identitas }>('/api/web-settings/update', form, true);
            setIdentitas(balasan.data);
            return balasan.message;
        });

    const alihToggle = (toggle_type: string, value: boolean) =>
        jalankan(async () => {
            const balasan = await api<{ message: string; data: KeadaanToggle }>('/api/web-settings/toggle', {
                toggle_type,
                value,
            });
            setIdentitas((lama) => (lama ? { ...lama, ...balasan.data } : lama));
            return balasan.message;
        });

    const bpjsKosong: Bpjs = {
        KPFK: '',
        CONSID: '',
        USERNAME: '',
        PASSWORD: '',
        SECRET_KEY: '',
        USER_KEY: '',
        user_mjkn: null,
        password_mjkn: null,
        kedeputian_wilayah: null,
        kantor_cabang: null,
    };
    const sehatKosong: Sehat = { org_id: '', client_id: '', client_secret: '' };
    const buatUlangToken = () =>
        jalankan(async () => {
            const balasan = await api<{ message: string; data: { token_monitor: string } }>(
                '/api/web-settings/token-monitor',
                {},
            );
            setIdentitas((lama) => (lama ? { ...lama, token_monitor: balasan.data.token_monitor } : lama));
            setTersalin(false);
            return balasan.message;
        });

    const salinToken = async () => {
        if (!identitas?.token_monitor) return;
        try {
            await navigator.clipboard.writeText(identitas.token_monitor);
            setTersalin(true);
            window.setTimeout(() => setTersalin(false), 2000);
        } catch {
            // Papan klip tidak tersedia; token tetap bisa disalin manual dari tampilan.
        }
    };

    const nilaiBpjs = bpjs ?? bpjsKosong;
    const nilaiSehat = sehat ?? sehatKosong;

    return (
        <AppLayout>
            <h1 className="text-2xl font-semibold">{s.pengaturan}</h1>
            <div className="mt-4 space-y-3">
                <Flash />
                <DaftarGalat galat={galat} />
                {pesan ? (
                    <div className="rounded-md border border-emerald-200 bg-emerald-50 px-4 py-3 text-sm text-emerald-800">
                        {pesan}
                    </div>
                ) : null}
            </div>

            <section className="mt-6 rounded-lg border border-stone-200 bg-white p-5 shadow-sm">
                <h2 className="font-semibold">{s.identitasAplikasi}</h2>
                {identitas ? (
                    <form
                        className="mt-4 grid gap-4 sm:grid-cols-2"
                        onSubmit={(e) => {
                            e.preventDefault();
                            void simpanIdentitas();
                        }}
                    >
                        <Field label={s.nama}>
                            <input
                                className={inputCls}
                                value={identitas.nama ?? ''}
                                required
                                onChange={(e) => setIdentitas({ ...identitas, nama: e.target.value })}
                            />
                        </Field>
                        <Field label={s.kodeKlinik}>
                            <input
                                className={inputCls}
                                value={identitas.kode_klinik ?? ''}
                                required
                                onChange={(e) => setIdentitas({ ...identitas, kode_klinik: e.target.value })}
                            />
                        </Field>
                        <Field label={s.kodeGrupKlinik}>
                            <input
                                className={inputCls}
                                value={identitas.kode_group_klinik ?? ''}
                                onChange={(e) => setIdentitas({ ...identitas, kode_group_klinik: e.target.value })}
                            />
                        </Field>
                        <Field label={s.teleponLabel}>
                            <input
                                className={inputCls}
                                value={identitas.no_telp ?? ''}
                                onChange={(e) => setIdentitas({ ...identitas, no_telp: e.target.value })}
                            />
                        </Field>
                        <div className="sm:col-span-2">
                            <Field label={s.alamat}>
                                <input
                                    className={inputCls}
                                    value={identitas.alamat ?? ''}
                                    required
                                    onChange={(e) => setIdentitas({ ...identitas, alamat: e.target.value })}
                                />
                            </Field>
                        </div>
                        <Field label={s.videoYoutube}>
                            <input
                                className={inputCls}
                                value={identitas.video_youtube ?? ''}
                                onChange={(e) => setIdentitas({ ...identitas, video_youtube: e.target.value })}
                            />
                        </Field>
                        <Field
                            label={s.logoAplikasi}
                            hint={
                                identitas.profile_image
                                    ? isi(s.logoSaatIni, { nama: identitas.profile_image })
                                    : s.belumLogo
                            }
                        >
                            <input id="logo" type="file" accept="image/*" className={inputCls} />
                        </Field>
                        <div className="flex items-end sm:col-span-2">
                            <button type="submit" className={btnPrimary} disabled={sibuk}>
                                {sibuk ? s.menyimpan : s.simpanIdentitas}
                            </button>
                        </div>
                    </form>
                ) : (
                    <p className="mt-3 text-sm text-stone-500">{s.memuatPengaturan}</p>
                )}
            </section>

            <section className="mt-6 rounded-lg border border-stone-200 bg-white p-5 shadow-sm">
                <h2 className="font-semibold">{s.layananLuar}</h2>
                {identitas ? (
                    <div className="mt-4 space-y-3">
                        {(
                            [
                                ['toggleBPJS', 'BPJS', identitas.is_bpjs_active],
                                ['toggleSatusehat', 'Satu Sehat', identitas.is_satusehat_active],
                                ['toggleGudangutama', s.gudangUtama, identitas.is_gudangutama_active],
                            ] as const
                        ).map(([kode, label, nilai]) => (
                            <label
                                key={kode}
                                className="flex items-center justify-between rounded-md border border-stone-200 px-4 py-3"
                            >
                                <span className="text-sm font-medium">{label}</span>
                                <input
                                    type="checkbox"
                                    className="size-5"
                                    checked={nilai}
                                    disabled={sibuk}
                                    onChange={(e) => void alihToggle(kode, e.target.checked)}
                                />
                            </label>
                        ))}
                    </div>
                ) : null}
            </section>

            <section className="mt-6 rounded-lg border border-stone-200 bg-white p-5 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <h2 className="flex items-center gap-2 font-semibold">
                    <i className="fa-solid fa-key text-teal-600" aria-hidden="true" />
                    {s.tokenMonitor}
                </h2>
                {identitas?.token_monitor ? (
                    <>
                        <div className="mt-4 flex flex-wrap items-center gap-2">
                            <code className="min-w-0 flex-1 truncate rounded-md bg-stone-100 px-3 py-2 font-mono text-sm dark:bg-stone-800">
                                {identitas.token_monitor}
                            </code>
                            <button type="button" className={btnSecondary} onClick={() => void salinToken()}>
                                <i className={`fa-solid ${tersalin ? 'fa-check' : 'fa-copy'}`} aria-hidden="true" />
                                {tersalin ? s.tersalin : s.salinToken}
                            </button>
                            <button
                                type="button"
                                className={btnDanger}
                                disabled={sibuk}
                                onClick={() => setKonfirmasiToken(true)}
                            >
                                <i className="fa-solid fa-rotate" aria-hidden="true" />
                                {s.buatUlangToken}
                            </button>
                        </div>
                        <div className="mt-3 space-y-1 font-mono text-xs break-all text-stone-500">
                            <p>/monitor/pendaftaran?token={identitas.token_monitor}</p>
                            <p>/monitor/perawat?token={identitas.token_monitor}</p>
                            <p>/monitor/dokter?token={identitas.token_monitor}</p>
                        </div>
                    </>
                ) : (
                    <>
                        <p className="mt-3 text-sm text-stone-500">{s.belumAdaToken}</p>
                        <button
                            type="button"
                            className={`${btnPrimary} mt-4`}
                            disabled={sibuk}
                            onClick={() => setKonfirmasiToken(true)}
                        >
                            <i className="fa-solid fa-key" aria-hidden="true" />
                            {s.buatToken}
                        </button>
                    </>
                )}
            </section>

            <ModalHapus
                terbuka={konfirmasiToken}
                judul={s.buatUlangToken}
                keterangan={s.tokenMonitorPeringatan}
                labelBatal={s.batal}
                labelHapus={s.buatUlangToken}
                onBatal={() => setKonfirmasiToken(false)}
                onYa={() => {
                    setKonfirmasiToken(false);
                    void buatUlangToken();
                }}
            />

            <section className="mt-6 rounded-lg border border-stone-200 bg-white p-5 shadow-sm">
                <h2 className="font-semibold">{s.kredensialBpjs}</h2>
                <form
                    className="mt-4 grid gap-4 sm:grid-cols-2"
                    onSubmit={(e) => {
                        e.preventDefault();
                        void jalankan(async () => {
                            const balasan = await api<{ message: string }>('/api/web-settings/set-bpjs', nilaiBpjs);
                            return balasan.message;
                        });
                    }}
                >
                    {(
                        [
                            'KPFK',
                            'CONSID',
                            'USERNAME',
                            'PASSWORD',
                            'SECRET_KEY',
                            'USER_KEY',
                            'user_mjkn',
                            'password_mjkn',
                            'kedeputian_wilayah',
                            'kantor_cabang',
                        ] as const
                    ).map((k) => (
                        <Field key={k} label={k}>
                            <input
                                className={inputCls}
                                type={
                                    k.includes('PASSWORD') || k === 'password_mjkn' || k === 'SECRET_KEY'
                                        ? 'password'
                                        : 'text'
                                }
                                value={nilaiBpjs[k] ?? ''}
                                required={['KPFK', 'CONSID', 'USERNAME', 'PASSWORD', 'SECRET_KEY', 'USER_KEY'].includes(
                                    k,
                                )}
                                onChange={(e) => setBpjs({ ...nilaiBpjs, [k]: e.target.value })}
                            />
                        </Field>
                    ))}
                    <div className="flex items-end sm:col-span-2">
                        <button type="submit" className={btnPrimary} disabled={sibuk}>
                            {s.simpanKredensialBpjs}
                        </button>
                    </div>
                </form>
            </section>

            <section className="mt-6 rounded-lg border border-stone-200 bg-white p-5 shadow-sm">
                <h2 className="font-semibold">{s.kredensialSatuSehat}</h2>
                <form
                    className="mt-4 grid gap-4 sm:grid-cols-2"
                    onSubmit={(e) => {
                        e.preventDefault();
                        void jalankan(async () => {
                            const balasan = await api<{ message: string }>(
                                '/api/web-settings/set-satusehat',
                                nilaiSehat,
                            );
                            return balasan.message;
                        });
                    }}
                >
                    {(
                        [
                            ['org_id', 'Org ID'],
                            ['client_id', 'Client ID'],
                            ['client_secret', 'Client Secret'],
                        ] as const
                    ).map(([k, label]) => (
                        <Field key={k} label={label}>
                            <input
                                className={inputCls}
                                type={k === 'client_secret' ? 'password' : 'text'}
                                value={nilaiSehat[k]}
                                required
                                onChange={(e) => setSehat({ ...nilaiSehat, [k]: e.target.value })}
                            />
                        </Field>
                    ))}
                    <div className="flex items-end sm:col-span-2">
                        <button type="submit" className={btnPrimary} disabled={sibuk}>
                            {s.simpanKredensialSehat}
                        </button>
                    </div>
                </form>
            </section>

            <section className="mt-6 rounded-lg border border-stone-200 bg-white p-5 shadow-sm">
                <h2 className="font-semibold">{s.gudangUtama}</h2>
                {databases.length === 0 ? (
                    <p className="mt-3 text-sm text-stone-500">{s.belumDatabaseEksternal}</p>
                ) : (
                    <div className="mt-4 flex flex-wrap items-end gap-3">
                        <Field label={s.databaseAktif}>
                            <select
                                className={inputCls}
                                value={gudangDipilih}
                                onChange={(e) => setGudangDipilih(e.target.value)}
                            >
                                <option value="">{s.pilihDatabase}</option>
                                {databases.map((d) => (
                                    <option key={d.id} value={d.database}>
                                        {d.database}
                                        {d.active ? (bahasa === 'en' ? ' (active)' : ' (aktif)') : ''}
                                    </option>
                                ))}
                            </select>
                        </Field>
                        <button
                            type="button"
                            className={btnPrimary}
                            disabled={sibuk || !gudangDipilih}
                            onClick={() =>
                                void jalankan(async () => {
                                    const balasan = await api<{ message: string }>(
                                        '/api/web-settings/set-active-gudang',
                                        {
                                            gudang_utama_id: gudangDipilih,
                                        },
                                    );
                                    setDatabases((lama) =>
                                        lama.map((d) => ({ ...d, active: d.database === gudangDipilih })),
                                    );
                                    return balasan.message;
                                })
                            }
                        >
                            {s.jadikanGudangUtama}
                        </button>
                        <button
                            type="button"
                            className={btnDanger}
                            disabled={sibuk}
                            onClick={() =>
                                void jalankan(async () => {
                                    const balasan = await api<{ message: string }>(
                                        '/api/web-settings/reset-active-gudang',
                                    );
                                    setDatabases((lama) => lama.map((d) => ({ ...d, active: false })));
                                    return balasan.message;
                                })
                            }
                        >
                            {s.aturUlang}
                        </button>
                        <button type="button" className={btnSecondary} onClick={() => window.location.reload()}>
                            {s.muatUlangData}
                        </button>
                    </div>
                )}
            </section>
        </AppLayout>
    );
}
