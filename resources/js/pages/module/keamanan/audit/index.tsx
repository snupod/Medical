import { router, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { GalatApi, kirimJson } from '../../../../api';
import { kamus } from '../../../../bahasa';
import {
    btnPrimary,
    btnSecondary,
    Field,
    Flash,
    inputCls,
    NomorHalaman,
    ToastLokal,
} from '../../../../components/Controls';
import AppLayout from '../../../../layouts/AppLayout';
import type { Paged, SharedProps } from '../../../../types';

interface ButirAudit {
    id: number;
    pertanyaan: string;
    urutan: number;
    aktif: boolean;
}

interface PaketAudit {
    id: number;
    nama: string;
    kode: string;
    deskripsi: string | null;
    items: ButirAudit[];
}

interface BarisHasil {
    id: number;
    bundle: string | null;
    kode: string | null;
    tanggal: string;
    lokasi: string | null;
    nomor_register: string | null;
    skor_persen: number;
    catatan: string | null;
}

interface Props {
    daftar: PaketAudit[];
    hasils: Paged<BarisHasil>;
    filter: { bundle_id: number };
}

export default function AuditBundle(props: Props) {
    const page = usePage<SharedProps>();
    const s = kamus[page.props.tampilan.bahasa];
    const { daftar, hasils, filter } = props;
    const bolehKelola = page.props.auth.permissions.includes('audit_keselamatan.create');

    const [bundleId, setBundleId] = useState(filter.bundle_id ? String(filter.bundle_id) : '');
    const [catatTerbuka, setCatatTerbuka] = useState(false);
    const [paketTerbuka, setPaketTerbuka] = useState(false);
    const [butirTerbuka, setButirTerbuka] = useState(false);
    const [galat, setGalat] = useState('');
    const [mengirim, setMengirim] = useState(false);
    const [toast, setToast] = useState<{ pesan: string; kunci: number } | null>(null);

    const kabarGalat = (e: unknown) => setGalat(e instanceof GalatApi ? e.message : 'Permintaan gagal.');

    const simpanHasil = async (badan: Record<string, unknown>) => {
        setMengirim(true);
        setGalat('');
        try {
            const balasan = await kirimJson<{ success: boolean; message: string }>('/keamanan/audit-bundle', badan);
            setCatatTerbuka(false);
            setToast({ pesan: balasan.message, kunci: Date.now() });
            router.reload();
        } catch (e) {
            kabarGalat(e);
        } finally {
            setMengirim(false);
        }
    };

    const simpanPaket = async (badan: Record<string, unknown>) => {
        setMengirim(true);
        setGalat('');
        try {
            await kirimJson('/keamanan/audit-bundle/paket', badan);
            setPaketTerbuka(false);
            setToast({ pesan: s.tambahPaket, kunci: Date.now() });
            router.reload();
        } catch (e) {
            kabarGalat(e);
        } finally {
            setMengirim(false);
        }
    };

    const simpanButir = async (badan: Record<string, unknown>) => {
        setMengirim(true);
        setGalat('');
        try {
            await kirimJson('/keamanan/audit-bundle/butir', badan);
            setButirTerbuka(false);
            setToast({ pesan: s.tambahButir, kunci: Date.now() });
            router.reload();
        } catch (e) {
            kabarGalat(e);
        } finally {
            setMengirim(false);
        }
    };

    const saringPaket = (nilai: string) => {
        setBundleId(nilai);
        const kueri: Record<string, string | number> = { page: 1 };
        if (nilai) kueri.bundle_id = nilai;
        router.get('/keamanan/audit-bundle', kueri, {
            preserveState: true,
            preserveScroll: true,
            replace: true,
        });
    };

    const th = 'px-3 py-3 text-left text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400';

    return (
        <AppLayout>
            <Flash />
            <div className="flex flex-wrap items-end justify-between gap-3">
                <div>
                    <h1 className="mt-2 text-2xl font-bold">{s.auditBundle}</h1>
                    <p className="mt-1 text-sm text-stone-500">
                        {s.halamanDari
                            .replace('{a}', String(hasils.current_page))
                            .replace('{b}', String(hasils.last_page))
                            .replace('{n}', String(hasils.total))}
                    </p>
                </div>
                {bolehKelola ? (
                    <div className="flex gap-2">
                        <button
                            type="button"
                            className={btnSecondary}
                            onClick={() => {
                                setGalat('');
                                setPaketTerbuka(true);
                            }}
                        >
                            <i className="fa-solid fa-box" aria-hidden="true" />
                            {s.tambahPaket}
                        </button>
                        <button
                            type="button"
                            className={btnSecondary}
                            onClick={() => {
                                setGalat('');
                                setButirTerbuka(true);
                            }}
                        >
                            <i className="fa-solid fa-list-check" aria-hidden="true" />
                            {s.tambahButir}
                        </button>
                        <button
                            type="button"
                            className={btnPrimary}
                            onClick={() => {
                                setGalat('');
                                setCatatTerbuka(true);
                            }}
                        >
                            <i className="fa-solid fa-plus" aria-hidden="true" />
                            {s.catatAudit}
                        </button>
                    </div>
                ) : null}
            </div>

            <section className="mt-4 overflow-hidden rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <div className="flex flex-wrap items-center gap-3 border-b border-stone-100 px-4 py-3 dark:border-stone-800">
                    <label className="flex items-center gap-2 text-xs font-medium text-stone-500">
                        {s.paketAudit}
                        <select
                            value={bundleId}
                            onChange={(e) => saringPaket(e.target.value)}
                            aria-label={s.paketAudit}
                            className={`${inputCls} w-auto`}
                        >
                            <option value="">{s.semua}</option>
                            {daftar.map((p) => (
                                <option key={p.id} value={p.id}>
                                    {p.nama}
                                </option>
                            ))}
                        </select>
                    </label>
                </div>
                <table className="w-full table-fixed text-left text-sm">
                    <colgroup>
                        <col className="w-[14%]" />
                        <col className="w-[24%]" />
                        <col className="w-[14%]" />
                        <col className="w-[16%]" />
                        <col className="w-[16%]" />
                        <col className="w-[16%]" />
                    </colgroup>
                    <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                        <tr>
                            <th className={th}>{s.tanggal}</th>
                            <th className={th}>{s.paketAudit}</th>
                            <th className={th}>{s.lokasi}</th>
                            <th className={th}>{s.nomorRegister}</th>
                            <th className={th}>{s.skor}</th>
                            <th className={th}>{s.catatan}</th>
                        </tr>
                    </thead>
                    <tbody className="[&>tr:nth-child(even)]:bg-stone-50/60 dark:[&>tr:nth-child(even)]:bg-stone-800/40">
                        {hasils.data.map((h) => (
                            <tr
                                key={h.id}
                                className="border-b border-stone-100 last:border-0 hover:bg-stone-100/80 dark:border-stone-800 dark:hover:bg-stone-800/70"
                            >
                                <td className="px-3 py-3 whitespace-nowrap">{h.tanggal}</td>
                                <td className="px-3 py-3 break-words">{h.bundle ?? '—'}</td>
                                <td className="px-3 py-3 break-words">{h.lokasi || '—'}</td>
                                <td className="px-3 py-3 font-mono text-xs break-all">{h.nomor_register || '—'}</td>
                                <td className="px-3 py-3 font-medium">{h.skor_persen}%</td>
                                <td className="px-3 py-3 break-words">{h.catatan || '—'}</td>
                            </tr>
                        ))}
                        {hasils.data.length === 0 ? (
                            <tr>
                                <td colSpan={6} className="px-4 py-10 text-center text-stone-500">
                                    {s.belumAdaData}
                                </td>
                            </tr>
                        ) : null}
                    </tbody>
                </table>
                <div className="flex flex-wrap items-center justify-between gap-2 border-t border-stone-200 px-4 py-3 text-sm text-stone-600 dark:border-stone-800 dark:text-stone-300">
                    <span>
                        {s.halamanDari
                            .replace('{a}', String(hasils.current_page))
                            .replace('{b}', String(hasils.last_page))
                            .replace('{n}', String(hasils.total))}
                    </span>
                    <NomorHalaman
                        aktif={hasils.current_page}
                        total={hasils.last_page}
                        onPilih={(n) =>
                            router.visit(
                                `/keamanan/audit-bundle?page=${n}${bundleId ? `&bundle_id=${bundleId}` : ''}`,
                                { preserveScroll: true },
                            )
                        }
                    />
                </div>
            </section>

            {catatTerbuka ? (
                <FormCatatHasil
                    daftar={daftar}
                    galat={galat}
                    mengirim={mengirim}
                    onTutup={() => setCatatTerbuka(false)}
                    onSimpan={(badan) => void simpanHasil(badan)}
                />
            ) : null}
            {paketTerbuka ? (
                <FormPaket
                    galat={galat}
                    mengirim={mengirim}
                    onTutup={() => setPaketTerbuka(false)}
                    onSimpan={(badan) => void simpanPaket(badan)}
                />
            ) : null}
            {butirTerbuka ? (
                <FormButir
                    daftar={daftar}
                    galat={galat}
                    mengirim={mengirim}
                    onTutup={() => setButirTerbuka(false)}
                    onSimpan={(badan) => void simpanButir(badan)}
                />
            ) : null}
            {toast ? (
                <ToastLokal
                    pesan={toast.pesan}
                    jenis="sukses"
                    kunci={toast.kunci}
                    labelTutup={s.tutup}
                    onTutup={() => setToast(null)}
                />
            ) : null}
        </AppLayout>
    );
}

function BingkaiModal({
    judul,
    onTutup,
    children,
    kaki,
}: {
    judul: string;
    onTutup: () => void;
    children: React.ReactNode;
    kaki: React.ReactNode;
}) {
    const s = kamus[usePage<SharedProps>().props.tampilan.bahasa];
    return (
        <div
            className="fixed inset-0 z-50 flex items-center justify-center bg-black/40 px-4 py-4"
            onMouseDown={(e) => {
                if (e.target === e.currentTarget) onTutup();
            }}
        >
            <div
                role="dialog"
                aria-modal="true"
                aria-label={judul}
                className="flex max-h-[calc(100vh-2rem)] w-full max-w-2xl flex-col overflow-hidden rounded-xl bg-white shadow-2xl dark:bg-stone-900"
            >
                <div className="flex items-center justify-between gap-3 border-b border-stone-100 px-5 py-4 dark:border-stone-800">
                    <h2 className="font-semibold">{judul}</h2>
                    <button
                        type="button"
                        onClick={onTutup}
                        aria-label={s.tutup}
                        className="cursor-pointer rounded-md p-1 text-stone-400 hover:bg-stone-50 hover:text-stone-700 dark:hover:bg-stone-800"
                    >
                        <i className="fa-solid fa-xmark text-xl" aria-hidden="true" />
                    </button>
                </div>
                <div className="overflow-y-auto px-5 py-4">{children}</div>
                <div className="flex items-center justify-end gap-2 border-t border-stone-100 px-5 py-4 dark:border-stone-800">
                    {kaki}
                </div>
            </div>
        </div>
    );
}

function FormCatatHasil({
    daftar,
    galat,
    mengirim,
    onTutup,
    onSimpan,
}: {
    daftar: PaketAudit[];
    galat: string;
    mengirim: boolean;
    onTutup: () => void;
    onSimpan: (badan: Record<string, unknown>) => void;
}) {
    const s = kamus[usePage<SharedProps>().props.tampilan.bahasa];
    const [bundleId, setBundleId] = useState(daftar[0]?.id ? String(daftar[0].id) : '');
    const [tanggal, setTanggal] = useState(() => new Date().toISOString().slice(0, 10));
    const [lokasi, setLokasi] = useState('');
    const [nomorRegister, setNomorRegister] = useState('');
    const [catatan, setCatatan] = useState('');
    const [jawaban, setJawaban] = useState<Record<number, { ya: boolean; tidak_aplikabel: boolean }>>({});

    const paket = daftar.find((p) => String(p.id) === bundleId);

    return (
        <BingkaiModal
            judul={s.catatAudit}
            onTutup={onTutup}
            kaki={
                <>
                    <button type="button" className={btnSecondary} onClick={onTutup}>
                        {s.batal}
                    </button>
                    <button
                        type="button"
                        className={btnPrimary}
                        disabled={mengirim || !bundleId}
                        onClick={() =>
                            onSimpan({
                                audit_bundle_id: Number(bundleId),
                                tanggal,
                                lokasi: lokasi || null,
                                nomor_register: nomorRegister || null,
                                catatan: catatan || null,
                                jawaban: (paket?.items ?? []).map((item) => ({
                                    item_id: item.id,
                                    ya: jawaban[item.id]?.ya ?? false,
                                    tidak_aplikabel: jawaban[item.id]?.tidak_aplikabel ?? false,
                                })),
                            })
                        }
                    >
                        {mengirim ? s.menyimpan : s.simpan}
                    </button>
                </>
            }
        >
            <div className="grid gap-4">
                <Field label={s.paketAudit}>
                    <select value={bundleId} onChange={(e) => setBundleId(e.target.value)} className={inputCls}>
                        <option value="">{s.pilih}</option>
                        {daftar.map((p) => (
                            <option key={p.id} value={p.id}>
                                {p.nama}
                            </option>
                        ))}
                    </select>
                </Field>
                <div className="grid gap-4 sm:grid-cols-3">
                    <Field label={s.tanggal}>
                        <input
                            type="date"
                            value={tanggal}
                            onChange={(e) => setTanggal(e.target.value)}
                            className={inputCls}
                        />
                    </Field>
                    <Field label={s.lokasi}>
                        <input
                            value={lokasi}
                            onChange={(e) => setLokasi(e.target.value)}
                            maxLength={120}
                            className={inputCls}
                        />
                    </Field>
                    <Field label={s.nomorRegister}>
                        <input
                            value={nomorRegister}
                            onChange={(e) => setNomorRegister(e.target.value)}
                            maxLength={60}
                            className={inputCls}
                        />
                    </Field>
                </div>
                {paket && paket.items.length > 0 ? (
                    <div className="space-y-2">
                        {paket.items.map((item) => (
                            <div
                                key={item.id}
                                className="flex flex-wrap items-center gap-3 rounded-lg border border-stone-200 px-3 py-2 dark:border-stone-700"
                            >
                                <p className="min-w-48 flex-1 text-sm">
                                    {item.urutan}. {item.pertanyaan}
                                </p>
                                <label className="flex items-center gap-1.5 text-sm">
                                    <input
                                        type="checkbox"
                                        checked={jawaban[item.id]?.ya ?? false}
                                        onChange={(e) =>
                                            setJawaban((lama) => ({
                                                ...lama,
                                                [item.id]: {
                                                    ya: e.target.checked,
                                                    tidak_aplikabel: lama[item.id]?.tidak_aplikabel ?? false,
                                                },
                                            }))
                                        }
                                        className="size-4 accent-teal-700"
                                    />
                                    {s.ya}
                                </label>
                                <label className="flex items-center gap-1.5 text-sm">
                                    <input
                                        type="checkbox"
                                        checked={jawaban[item.id]?.tidak_aplikabel ?? false}
                                        onChange={(e) =>
                                            setJawaban((lama) => ({
                                                ...lama,
                                                [item.id]: {
                                                    ya: lama[item.id]?.ya ?? false,
                                                    tidak_aplikabel: e.target.checked,
                                                },
                                            }))
                                        }
                                        className="size-4 accent-teal-700"
                                    />
                                    {s.tidakBerlaku}
                                </label>
                            </div>
                        ))}
                    </div>
                ) : null}
                <Field label={s.catatan}>
                    <textarea
                        value={catatan}
                        onChange={(e) => setCatatan(e.target.value)}
                        rows={2}
                        maxLength={2000}
                        className={inputCls}
                    />
                </Field>
                {galat ? <p className="text-xs font-medium text-red-700">{galat}</p> : null}
            </div>
        </BingkaiModal>
    );
}

function FormPaket({
    galat,
    mengirim,
    onTutup,
    onSimpan,
}: {
    galat: string;
    mengirim: boolean;
    onTutup: () => void;
    onSimpan: (badan: Record<string, unknown>) => void;
}) {
    const s = kamus[usePage<SharedProps>().props.tampilan.bahasa];
    const [nama, setNama] = useState('');
    const [kode, setKode] = useState('');
    const [deskripsi, setDeskripsi] = useState('');
    const [aktif, setAktif] = useState(true);
    return (
        <BingkaiModal
            judul={s.tambahPaket}
            onTutup={onTutup}
            kaki={
                <>
                    <button type="button" className={btnSecondary} onClick={onTutup}>
                        {s.batal}
                    </button>
                    <button
                        type="button"
                        className={btnPrimary}
                        disabled={mengirim || !nama.trim() || !kode.trim()}
                        onClick={() => onSimpan({ nama, kode, deskripsi: deskripsi || null, aktif })}
                    >
                        {mengirim ? s.menyimpan : s.simpan}
                    </button>
                </>
            }
        >
            <div className="grid gap-4">
                <Field label={`${s.nama} *`}>
                    <input
                        value={nama}
                        onChange={(e) => setNama(e.target.value)}
                        maxLength={150}
                        className={inputCls}
                    />
                </Field>
                <Field label={`${s.kode} *`}>
                    <input value={kode} onChange={(e) => setKode(e.target.value)} maxLength={40} className={inputCls} />
                </Field>
                <Field label={s.catatan}>
                    <textarea
                        value={deskripsi}
                        onChange={(e) => setDeskripsi(e.target.value)}
                        rows={2}
                        maxLength={2000}
                        className={inputCls}
                    />
                </Field>
                <label className="flex items-center gap-2 text-sm font-medium text-stone-700 dark:text-stone-200">
                    <input
                        type="checkbox"
                        checked={aktif}
                        onChange={(e) => setAktif(e.target.checked)}
                        className="size-4 accent-teal-700"
                    />
                    {s.aktif}
                </label>
                {galat ? <p className="text-xs font-medium text-red-700">{galat}</p> : null}
            </div>
        </BingkaiModal>
    );
}

function FormButir({
    daftar,
    galat,
    mengirim,
    onTutup,
    onSimpan,
}: {
    daftar: PaketAudit[];
    galat: string;
    mengirim: boolean;
    onTutup: () => void;
    onSimpan: (badan: Record<string, unknown>) => void;
}) {
    const s = kamus[usePage<SharedProps>().props.tampilan.bahasa];
    const [bundleId, setBundleId] = useState(daftar[0]?.id ? String(daftar[0].id) : '');
    const [pertanyaan, setPertanyaan] = useState('');
    const [urutan, setUrutan] = useState('');
    const [aktif, setAktif] = useState(true);
    return (
        <BingkaiModal
            judul={s.tambahButir}
            onTutup={onTutup}
            kaki={
                <>
                    <button type="button" className={btnSecondary} onClick={onTutup}>
                        {s.batal}
                    </button>
                    <button
                        type="button"
                        className={btnPrimary}
                        disabled={mengirim || !bundleId || !pertanyaan.trim()}
                        onClick={() =>
                            onSimpan({
                                audit_bundle_id: Number(bundleId),
                                pertanyaan,
                                urutan: urutan === '' ? null : Number(urutan),
                                aktif,
                            })
                        }
                    >
                        {mengirim ? s.menyimpan : s.simpan}
                    </button>
                </>
            }
        >
            <div className="grid gap-4">
                <Field label={s.paketAudit}>
                    <select value={bundleId} onChange={(e) => setBundleId(e.target.value)} className={inputCls}>
                        <option value="">{s.pilih}</option>
                        {daftar.map((p) => (
                            <option key={p.id} value={p.id}>
                                {p.nama}
                            </option>
                        ))}
                    </select>
                </Field>
                <Field label={`${s.pertanyaan} *`}>
                    <input value={pertanyaan} onChange={(e) => setPertanyaan(e.target.value)} className={inputCls} />
                </Field>
                <Field label={s.urutan}>
                    <input
                        value={urutan}
                        onChange={(e) => setUrutan(e.target.value)}
                        inputMode="numeric"
                        className={inputCls}
                    />
                </Field>
                <label className="flex items-center gap-2 text-sm font-medium text-stone-700 dark:text-stone-200">
                    <input
                        type="checkbox"
                        checked={aktif}
                        onChange={(e) => setAktif(e.target.checked)}
                        className="size-4 accent-teal-700"
                    />
                    {s.aktif}
                </label>
                {galat ? <p className="text-xs font-medium text-red-700">{galat}</p> : null}
            </div>
        </BingkaiModal>
    );
}
