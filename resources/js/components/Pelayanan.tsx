import { Link, router, usePage } from '@inertiajs/react';
import { useRef, useState, type ReactNode } from 'react';

import { isi, kamus } from '../bahasa';
import type { Paged, SharedProps } from '../types';
import { inputCls, NomorHalaman } from './Controls';

/** Nomor rawat untuk parameter rute: base64 aman-URL (backend menerjemahkan keduanya). */
export function enc(norawat: string): string {
    return btoa(norawat).replaceAll('+', '-').replaceAll('/', '_');
}

export interface DataPasienUmum {
    nomor_rm: string;
    nama: string;
    nomor_register: string;
    jenis_kelamin: string;
    penjamin: string;
    tanggal_lahir: string;
    umur: string;
    pst_prol?: string | null;
    pst_prb?: string | null;
}

export interface GcsOpsi {
    nama: string;
    skor: number;
    kode?: string;
}

export interface AlergiOpsi {
    kode: string;
    jenis_alergi: string;
    nama: string;
}

/** Kartu ringkasan pasien pada halaman pemeriksaan. */
export function KartuPasien({ pelayanan }: { pelayanan: DataPasienUmum }) {
    const s = kamus[usePage<SharedProps>().props.tampilan.bahasa];
    const baris: [string, string][] = [
        [s.nomorRm, pelayanan.nomor_rm],
        [s.nama, pelayanan.nama],
        [s.nomorRegister, pelayanan.nomor_register],
        [s.jenisKelamin, pelayanan.jenis_kelamin],
        [s.penjamin, pelayanan.penjamin || '—'],
        [s.tanggalLahir, pelayanan.tanggal_lahir || '—'],
        [s.usia, pelayanan.umur || '—'],
    ];
    return (
        <section className="rounded-lg border border-stone-200 bg-white px-4 py-3 shadow-sm dark:border-stone-800 dark:bg-stone-900">
            <h2 className="text-sm font-semibold">{s.dataPasien}</h2>
            <dl className="mt-2 grid gap-x-4 gap-y-1.5 text-sm sm:grid-cols-2 lg:grid-cols-4">
                {baris.map(([label, nilai]) => (
                    <div key={label}>
                        <dt className="text-xs font-medium text-stone-500">{label}</dt>
                        <dd className="font-medium break-words">{nilai}</dd>
                    </div>
                ))}
            </dl>
        </section>
    );
}

export function labelStatus(nilai: number, s: (typeof kamus)['id']): string {
    if (nilai <= 0) return s.stBelum;
    if (nilai === 1) return s.stProses;
    return s.stSelesai;
}

export function LencanaStatus({ nilai, judul }: { nilai: number; judul?: string }) {
    const s = kamus[usePage<SharedProps>().props.tampilan.bahasa];
    return (
        <span
            title={judul}
            className={`inline-flex items-center gap-1 rounded-full px-2 py-0.5 text-[11px] font-medium whitespace-nowrap ${
                nilai >= 2
                    ? 'bg-emerald-50 text-emerald-700 dark:bg-emerald-900/40 dark:text-emerald-200'
                    : nilai === 1
                      ? 'bg-sky-50 text-sky-700 dark:bg-sky-900/40 dark:text-sky-200'
                      : 'bg-stone-100 text-stone-600 dark:bg-stone-800 dark:text-stone-300'
            }`}
        >
            {labelStatus(nilai, s)}
        </span>
    );
}

export interface BarisDaftarUmum {
    id: number;
    nomor_rm: string;
    nomor_register: string;
    pasien: { nama: string | null } | null;
    dokter_name?: string | null;
    bidan?: { nama: string | null } | null;
    tindakan_button?: string;
    status_daftar?: number;
    status_perawat?: number;
    status_dokter?: number;
    status_bidan?: number;
    can_call?: boolean;
    perlu_rujuk?: boolean;
}

const kelasAksiKecil =
    'inline-flex items-center gap-1 rounded-md border border-stone-300 bg-white px-2 py-1 text-[11px] font-medium text-stone-700 shadow-sm hover:bg-stone-50 dark:border-stone-700 dark:bg-stone-800 dark:text-stone-200 dark:hover:bg-stone-700';

/** Tautan pemeriksaan menurut `tindakan_button` backend (soap/edit/Complete/half_complete). */
export function TombolPemeriksaan({ baris, dasar }: { baris: BarisDaftarUmum; dasar: string }) {
    const s = kamus[usePage<SharedProps>().props.tampilan.bahasa];
    const jenis = baris.tindakan_button;
    if (jenis === 'Complete' || jenis === 'half_complete') {
        return (
            <span
                className="inline-flex cursor-not-allowed items-center gap-1 rounded-md border border-stone-200 bg-stone-50 px-2 py-1 text-[11px] font-medium text-stone-400 dark:border-stone-800 dark:bg-stone-900"
                aria-disabled="true"
            >
                <i className="fa-solid fa-circle-check" aria-hidden="true" />
                {jenis === 'Complete' ? s.stSelesai : s.stProses}
            </span>
        );
    }
    const href =
        jenis === 'edit' ? `${dasar}/edit/${enc(baris.nomor_register)}` : `${dasar}/${enc(baris.nomor_register)}`;
    return (
        <Link href={href} className={kelasAksiKecil}>
            <i className={`fa-solid ${jenis === 'edit' ? 'fa-pen' : 'fa-stethoscope'}`} aria-hidden="true" />
            {jenis === 'edit' ? s.ubah : s.periksa}
        </Link>
    );
}

export { kelasAksiKecil };

/** Tabel daftar kunjungan bersama dasbor, SO perawat, dan SOAP dokter/bidan. */
export function DaftarKunjungan({
    judul,
    endpoint,
    data,
    filters,
    labelMedis,
    tampilkanStatus,
    renderAksi,
}: {
    judul: string;
    endpoint: string;
    data: Paged<BarisDaftarUmum>;
    filters: { search: string; per_page: number };
    labelMedis: string;
    tampilkanStatus?: boolean;
    renderAksi: (baris: BarisDaftarUmum) => ReactNode;
}) {
    const s = kamus[usePage<SharedProps>().props.tampilan.bahasa];
    const [kataCari, setKataCari] = useState(filters.search);
    const [perHalaman, setPerHalaman] = useState(filters.per_page);
    const timerCari = useRef<number | undefined>(undefined);

    const bukaSaringan = (cari: string, jumlah = perHalaman) => {
        const kueri: Record<string, string | number> = { page: 1 };
        if (cari.trim()) kueri.search = cari.trim();
        if (jumlah) kueri.per_page = jumlah;
        router.get(endpoint, kueri, { preserveState: true, preserveScroll: true, replace: true });
    };

    const urlHalaman = (halaman: number) => {
        const kueri = new URLSearchParams({ page: String(halaman) });
        if (filters.search) kueri.set('search', filters.search);
        if (filters.per_page) kueri.set('per_page', String(filters.per_page));
        return `${endpoint}?${kueri.toString()}`;
    };

    const th = 'px-3 py-3 text-left text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400';

    return (
        <>
            <div>
                <h1 className="mt-2 text-2xl font-bold">{judul}</h1>
                <p className="mt-1 text-sm text-stone-500">{isi(s.jumlahData, { n: data.total })}</p>
            </div>
            <section className="mt-4 overflow-hidden rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <div className="flex flex-wrap items-center gap-x-4 gap-y-2 border-b border-stone-100 px-4 py-3 dark:border-stone-800">
                    <div className="relative w-full max-w-sm">
                        <i
                            className="fa-solid fa-magnifying-glass pointer-events-none absolute top-1/2 left-3 -translate-y-1/2 text-stone-400 text-base"
                            aria-hidden="true"
                        />
                        <input
                            value={kataCari}
                            onChange={(e) => {
                                const nilai = e.target.value;
                                setKataCari(nilai);
                                window.clearTimeout(timerCari.current);
                                timerCari.current = window.setTimeout(() => bukaSaringan(nilai), 300);
                            }}
                            placeholder={s.cariKunjungan}
                            aria-label={s.cariKunjungan}
                            className={inputCls}
                            style={{ paddingLeft: '2.25rem' }}
                        />
                    </div>
                    <label className="flex items-center gap-2 text-xs font-medium whitespace-nowrap text-stone-500">
                        {s.barisPerHalaman}
                        <select
                            value={perHalaman}
                            onChange={(e) => {
                                const jumlah = Number(e.target.value);
                                setPerHalaman(jumlah);
                                bukaSaringan(kataCari, jumlah);
                            }}
                            aria-label={s.barisPerHalaman}
                            className={`${inputCls} w-auto`}
                        >
                            {[10, 25, 50, 100].map((n) => (
                                <option key={n} value={n}>
                                    {n}
                                </option>
                            ))}
                        </select>
                    </label>
                    <span className="ml-auto shrink-0 text-xs text-stone-500">
                        {isi(s.jumlahData, { n: data.total })}
                    </span>
                </div>
                <table className="w-full table-fixed text-left text-sm">
                    <colgroup>
                        <col className="w-[12%]" />
                        <col className="w-[15%]" />
                        <col className="w-[22%]" />
                        <col className="w-[15%]" />
                        {tampilkanStatus ? <col className="w-[16%]" /> : null}
                        <col />
                    </colgroup>
                    <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                        <tr>
                            <th className={th}>{s.nomorRm}</th>
                            <th className={th}>{s.nomorRegister}</th>
                            <th className={th}>{s.nama}</th>
                            <th className={th}>{labelMedis}</th>
                            {tampilkanStatus ? <th className={th}>{s.status}</th> : null}
                            <th className={`${th} text-right`}>{s.aksi}</th>
                        </tr>
                    </thead>
                    <tbody className="[&>tr:nth-child(even)]:bg-stone-50/60 dark:[&>tr:nth-child(even)]:bg-stone-800/40">
                        {data.data.map((b) => (
                            <tr
                                key={b.id}
                                className="border-b border-stone-100 transition-colors last:border-0 hover:bg-stone-100/80 dark:border-stone-800 dark:hover:bg-stone-800/70"
                            >
                                <td className="px-3 py-3 font-mono text-xs break-all">{b.nomor_rm}</td>
                                <td className="px-3 py-3 font-mono text-xs break-all">{b.nomor_register}</td>
                                <td className="px-3 py-3">
                                    <span className="font-medium break-words">{b.pasien?.nama || '—'}</span>
                                    {b.perlu_rujuk ? (
                                        <span className="ml-1.5 rounded bg-red-50 px-1.5 py-0.5 text-[10px] font-semibold text-red-700 dark:bg-red-950/40 dark:text-red-300">
                                            {s.rujukan}
                                        </span>
                                    ) : null}
                                </td>
                                <td className="px-3 py-3 break-words">{b.dokter_name ?? b.bidan?.nama ?? '—'}</td>
                                {tampilkanStatus ? (
                                    <td className="px-3 py-3">
                                        <span className="flex flex-wrap gap-1">
                                            <LencanaStatus nilai={b.status_daftar ?? 0} judul={s.status} />
                                            <LencanaStatus nilai={b.status_perawat ?? 0} judul={s.perawat} />
                                            <LencanaStatus
                                                nilai={b.status_dokter ?? b.status_bidan ?? 0}
                                                judul={labelMedis}
                                            />
                                        </span>
                                    </td>
                                ) : null}
                                <td className="px-3 py-3">
                                    <div className="flex flex-wrap items-center justify-end gap-1.5">
                                        {renderAksi(b)}
                                    </div>
                                </td>
                            </tr>
                        ))}
                        {data.data.length === 0 ? (
                            <tr>
                                <td colSpan={tampilkanStatus ? 6 : 5} className="px-4 py-10 text-center text-stone-500">
                                    <i
                                        className="fa-solid fa-hospital-user mb-3 block text-stone-300 text-4xl dark:text-stone-600"
                                        aria-hidden="true"
                                    />
                                    {s.belumAdaData}
                                </td>
                            </tr>
                        ) : null}
                    </tbody>
                </table>
                <div className="flex flex-wrap items-center justify-between gap-2 border-t border-stone-200 px-4 py-3 text-sm text-stone-600 dark:border-stone-800 dark:text-stone-300">
                    <span>
                        {isi(s.halamanDari, {
                            a: data.current_page,
                            b: data.last_page,
                            n: data.total,
                        })}
                    </span>
                    <NomorHalaman
                        aktif={data.current_page}
                        total={data.last_page}
                        onPilih={(n) => router.visit(urlHalaman(n), { preserveScroll: true })}
                    />
                </div>
            </section>
        </>
    );
}

export const FIELD_VITAL = [
    'sistol',
    'distol',
    'tensi',
    'suhu',
    'nadi',
    'rr',
    'tinggi',
    'berat',
    'spo2',
    'lingkar_perut',
    'nilai_bmi',
    'status_bmi',
    'jenis_alergi',
    'alergi',
    'eye',
    'verbal',
    'motorik',
    'kesadaran',
] as const;

/** Ambil nilai tanda vital dari baris tersimpan untuk prefill form. */
export function nilaiVitalDari(sumber: Record<string, unknown> | null | undefined): Record<string, string> {
    const hasil: Record<string, string> = {};
    for (const kunci of FIELD_VITAL) {
        const v = sumber?.[kunci];
        hasil[kunci] =
            v == null
                ? ''
                : typeof v === 'string'
                  ? v
                  : typeof v === 'number' || typeof v === 'boolean'
                    ? String(v)
                    : JSON.stringify(v);
    }
    return hasil;
}

/** Bidang tanda vital bersama SO perawat dan SOAP. */
export function FormTandaVital({
    nilai,
    ubah,
    galat,
    gcsEye,
    gcsVerbal,
    gcsMotorik,
    gcsKesadaran,
    alergiData,
}: {
    nilai: Record<string, string>;
    ubah: (kunci: string, v: string) => void;
    galat?: Record<string, string>;
    gcsEye?: GcsOpsi[];
    gcsVerbal?: GcsOpsi[];
    gcsMotorik?: GcsOpsi[];
    gcsKesadaran?: GcsOpsi[];
    alergiData?: AlergiOpsi[];
}) {
    const s = kamus[usePage<SharedProps>().props.tampilan.bahasa];
    const input = (kunci: string, label: string) => (
        <label className="block" key={kunci}>
            <span className="mb-1 block text-sm font-medium text-stone-700 dark:text-stone-200">{label}</span>
            <input value={nilai[kunci] ?? ''} onChange={(e) => ubah(kunci, e.target.value)} className={inputCls} />
            {galat?.[kunci] ? (
                <span className="mt-1 block text-xs font-medium text-red-700">{galat[kunci]}</span>
            ) : null}
        </label>
    );
    const pilihSkor = (kunci: string, label: string, daftar?: GcsOpsi[]) =>
        daftar ? (
            <label className="block" key={kunci}>
                <span className="mb-1 block text-sm font-medium text-stone-700 dark:text-stone-200">{label}</span>
                <select value={nilai[kunci] ?? ''} onChange={(e) => ubah(kunci, e.target.value)} className={inputCls}>
                    <option value="">{s.pilih}</option>
                    {daftar.map((o) => (
                        <option key={`${o.nama}-${o.skor}`} value={o.skor}>
                            {o.nama} ({o.skor})
                        </option>
                    ))}
                </select>
            </label>
        ) : (
            input(kunci, label)
        );

    return (
        <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
            {input('sistol', s.sistol)}
            {input('distol', s.distol)}
            {input('tensi', s.tensi)}
            {input('suhu', s.suhu)}
            {input('nadi', s.nadi)}
            {input('rr', s.rr)}
            {input('tinggi', s.tinggiBadan)}
            {input('berat', s.beratBadan)}
            {input('spo2', s.spo2)}
            {input('lingkar_perut', s.lingkarPerut)}
            {input('nilai_bmi', s.nilaiBmi)}
            {input('status_bmi', s.statusBmi)}
            {input('jenis_alergi', s.jenisAlergi)}
            {alergiData ? (
                <label className="block">
                    <span className="mb-1 block text-sm font-medium text-stone-700 dark:text-stone-200">
                        {s.alergi}
                    </span>
                    <select
                        value={nilai.alergi ?? ''}
                        onChange={(e) => ubah('alergi', e.target.value)}
                        className={inputCls}
                    >
                        <option value="">{s.pilih}</option>
                        {alergiData.map((a) => (
                            <option key={`${a.kode}-${a.nama}`} value={a.nama}>
                                {a.nama} ({a.jenis_alergi})
                            </option>
                        ))}
                    </select>
                </label>
            ) : (
                input('alergi', s.alergi)
            )}
            {pilihSkor('eye', `${s.gcs} Eye`, gcsEye)}
            {pilihSkor('verbal', `${s.gcs} Verbal`, gcsVerbal)}
            {pilihSkor('motorik', `${s.gcs} Motorik`, gcsMotorik)}
            {gcsKesadaran ? (
                <label className="block">
                    <span className="mb-1 block text-sm font-medium text-stone-700 dark:text-stone-200">
                        {s.kesadaran}
                    </span>
                    <select
                        value={nilai.kesadaran ?? ''}
                        onChange={(e) => ubah('kesadaran', e.target.value)}
                        className={inputCls}
                    >
                        <option value="">{s.pilih}</option>
                        {gcsKesadaran.map((o) => (
                            <option key={`${o.kode ?? o.nama}`} value={o.kode ?? o.nama}>
                                {o.nama}
                            </option>
                        ))}
                    </select>
                </label>
            ) : (
                input('kesadaran', s.kesadaran)
            )}
        </div>
    );
}
