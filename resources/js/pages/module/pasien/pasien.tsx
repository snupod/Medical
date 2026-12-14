import { Form, Link, router, usePage } from '@inertiajs/react';
import { useRef, useState } from 'react';

import { ambilJson } from '../../../api';
import { isi, kamus } from '../../../bahasa';
import {
    btnPrimary,
    btnSecondary,
    Field,
    Flash,
    inputCls,
    NomorHalaman,
    usePintasanMaster,
} from '../../../components/Controls';
import AppLayout from '../../../layouts/AppLayout';
import type { Paged, SharedProps } from '../../../types';

interface Opsi {
    id: number;
    nama: string;
}

interface Goldar extends Opsi {
    rhesus: string;
}

interface Wilayah {
    id: number;
    name: string;
    code: string;
}

interface Pasien {
    id: number;
    no_rm: string;
    nik: string | null;
    nama: string;
    no_bpjs: string | null;
    tempat_lahir: string | null;
    tanggal_lahir: string | null;
    alamat: string | null;
    telepon: string | null;
    verifikasi: number | null;
    created_at: string | null;
    rt: string | null;
    rw: string | null;
    kode_pos: string | null;
    provinsi_kode: string | null;
    kabupaten_kode: string | null;
    kecamatan_kode: string | null;
    desa_kode: string | null;
    seks: string | null;
    goldar: number | null;
    goldar_relation: { id: number; nama: string; rhesus: string } | null;
    pernikahan: string | null;
    kewarganegaraan: string;
    agama: string | null;
    pendidikan: string | null;
    pekerjaan: string | null;
    suku: number | null;
    bangsa: number | null;
    bahasa: number | null;
    kode_ihs: string | null;
    jenis_peserta_bpjs: string | null;
    kelas_bpjs: string | null;
    provide: string | null;
    kodeprovide: string | null;
    hubungan_keluarga: string | null;
    tgl_exp_bpjs: string | null;
    penjamin_2_nama: string | null;
    penjamin_2_no: string | null;
    penjamin_3_nama: string | null;
    penjamin_3_no: string | null;
    foto: string | null;
    gen_const: boolean;
}

interface Props {
    pasiensData: Paged<Pasien>;
    pasienallold: number;
    pasienallnewnow: number;
    pasienall: number;
    pasiennoverif: number;
    provinsi: Wilayah[];
    kelamin: Opsi[];
    goldar: Goldar[];
    pernikahan: Opsi[];
    agama: Opsi[];
    pendidikan: Opsi[];
    pekerjaan: { id: number; name: string }[];
    suku: Opsi[];
    bangsa: Opsi[];
    bahasa: Opsi[];
    asuransi: Opsi[];
    filters: { search: string; verifikasi: string; per_page: number };
}

const ENDPOINT = '/pasien';

function inisial(nama: string): string {
    return nama
        .split(' ')
        .map((kata) => kata[0])
        .filter(Boolean)
        .slice(0, 2)
        .join('')
        .toUpperCase();
}

function formatTanggal(nilai: string | null, locale: string): string {
    if (!nilai) return '—';
    const tanggal = new Date(`${nilai.slice(0, 10)}T00:00:00`);
    if (Number.isNaN(tanggal.getTime())) return nilai;
    return tanggal.toLocaleDateString(locale, { day: '2-digit', month: 'short', year: 'numeric' });
}

function KartuStatistik({
    label,
    nilai,
    ikon,
    wadahIkon,
    locale,
}: {
    label: string;
    nilai: number;
    ikon: string;
    wadahIkon: string;
    locale: string;
}) {
    return (
        <div className="group rounded-xl border border-stone-200 bg-white p-5 shadow-sm transition-shadow hover:shadow-md dark:border-stone-800 dark:bg-stone-900">
            <div className="flex items-start justify-between gap-3">
                <p className="text-sm text-stone-500">{label}</p>
                <span className={`flex size-10 shrink-0 items-center justify-center rounded-lg ${wadahIkon}`}>
                    <i
                        className={`${ikon} text-lg transition-transform duration-200 group-hover:scale-110`}
                        aria-hidden="true"
                    />
                </span>
            </div>
            <p className="mt-1 text-2xl font-bold">{nilai.toLocaleString(locale)}</p>
        </div>
    );
}

function awalVerifikasi(p: Pasien): Record<string, string> {
    const teks = (nilai: string | number | null | undefined) => (nilai == null ? '' : String(nilai));

    return {
        nama: p.nama,
        nik: teks(p.nik),
        tempat_lahir: teks(p.tempat_lahir),
        tanggal_lahir: teks(p.tanggal_lahir).slice(0, 10),
        provinsi: teks(p.provinsi_kode),
        kabupaten: teks(p.kabupaten_kode),
        kecamatan: teks(p.kecamatan_kode),
        desa: teks(p.desa_kode),
        rt: teks(p.rt),
        rw: teks(p.rw),
        kode_pos: teks(p.kode_pos),
        alamat: teks(p.alamat),
        noka: teks(p.no_bpjs),
        noihs: teks(p.kode_ihs),
        jenis_kartu: teks(p.jenis_peserta_bpjs),
        kelas: teks(p.kelas_bpjs),
        provide: teks(p.provide),
        kodeprovide: teks(p.kodeprovide),
        hubungan_keluarga: teks(p.hubungan_keluarga),
        tgl_exp_bpjs: teks(p.tgl_exp_bpjs).slice(0, 10),
        seks: teks(p.seks),
        goldar: teks(p.goldar),
        pernikahan: teks(p.pernikahan),
        kewarganegaraan: (p.kewarganegaraan || 'wni').toUpperCase(),
        agama: teks(p.agama),
        pendidikan: teks(p.pendidikan),
        status_kerja: teks(p.pekerjaan),
        telepon: teks(p.telepon),
        suku: teks(p.suku),
        bangsa: teks(p.bangsa),
        bahasa: teks(p.bahasa),
        penjamin_2: teks(p.penjamin_2_nama),
        penjamin_2_info: teks(p.penjamin_2_no),
        penjamin_3: teks(p.penjamin_3_nama),
        penjamin_3_info: teks(p.penjamin_3_no),
    };
}

export default function Pasien() {
    const props = usePage<SharedProps & Props>().props;
    const {
        pasiensData,
        pasienall,
        pasienallold,
        pasienallnewnow,
        pasiennoverif,
        provinsi,
        kelamin,
        goldar,
        pernikahan,
        agama,
        pendidikan,
        pekerjaan,
        suku,
        bangsa,
        bahasa,
        asuransi,
        filters,
        tampilan,
    } = props;
    const s = kamus[tampilan.bahasa];
    const locale = tampilan.bahasa === 'en' ? 'en-US' : 'id-ID';

    const [kataCari, setKataCari] = useState(filters.search);
    const [statusSaring, setStatusSaring] = useState(filters.verifikasi);
    const [perHalaman, setPerHalaman] = useState(filters.per_page);
    const timerCari = useRef<number | undefined>(undefined);
    const refCari = useRef<HTMLInputElement>(null);
    const [tambahTerbuka, setTambahTerbuka] = useState(false);

    const [verifikasiPasien, setVerifikasiPasien] = useState<Pasien | null>(null);
    const [formVerifikasi, setFormVerifikasi] = useState<Record<string, string>>({});
    const [aktif2, setAktif2] = useState(false);
    const [aktif3, setAktif3] = useState(false);
    const [fotoVerifikasi, setFotoVerifikasi] = useState<File | null>(null);
    const [galatVerifikasi, setGalatVerifikasi] = useState<Record<string, string>>({});
    const [mengirimVerifikasi, setMengirimVerifikasi] = useState(false);
    const [kabupatenList, setKabupatenList] = useState<Wilayah[]>([]);
    const [kecamatanList, setKecamatanList] = useState<Wilayah[]>([]);
    const [desaList, setDesaList] = useState<Wilayah[]>([]);

    usePintasanMaster({
        onTambah: () => setTambahTerbuka(true),
        onEscape: () => {
            setTambahTerbuka(false);
            setVerifikasiPasien(null);
        },
        refCari,
    });

    const bukaSaringan = (cari: string, status: string, jumlah = perHalaman) => {
        const kueri: Record<string, string | number> = { page: 1 };
        if (cari.trim()) kueri.search = cari.trim();
        if (status) kueri.verifikasi = status;
        if (jumlah) kueri.per_page = jumlah;
        router.get(ENDPOINT, kueri, { preserveState: true, preserveScroll: true, replace: true });
    };

    const urlHalaman = (halaman: number) => {
        const kueri = new URLSearchParams({ page: String(halaman) });
        if (filters.search) kueri.set('search', filters.search);
        if (filters.verifikasi) kueri.set('verifikasi', filters.verifikasi);
        if (filters.per_page) kueri.set('per_page', String(filters.per_page));
        return `${ENDPOINT}?${kueri.toString()}`;
    };

    const muatWilayah = async (p: Pasien) => {
        const awalan = provinsi.find((w) => w.code === p.provinsi_kode);
        if (!awalan) return;
        const kabupaten = await ambilJson<Wilayah[]>(`/pasien/kabupaten/${awalan.id}`).catch(() => []);
        setKabupatenList(kabupaten);
        const kab = kabupaten.find((w) => w.code === p.kabupaten_kode);
        if (!kab) return;
        const kecamatan = await ambilJson<Wilayah[]>(`/pasien/kecamatan/${kab.id}`).catch(() => []);
        setKecamatanList(kecamatan);
        const kec = kecamatan.find((w) => w.code === p.kecamatan_kode);
        if (!kec) return;
        setDesaList(await ambilJson<Wilayah[]>(`/pasien/desa/${kec.id}`).catch(() => []));
    };

    const bukaVerifikasi = (p: Pasien) => {
        setVerifikasiPasien(p);
        setFormVerifikasi(awalVerifikasi(p));
        setAktif2(Boolean(p.penjamin_2_nama));
        setAktif3(Boolean(p.penjamin_3_nama));
        setFotoVerifikasi(null);
        setGalatVerifikasi({});
        setKabupatenList([]);
        setKecamatanList([]);
        setDesaList([]);
        void muatWilayah(p);
    };

    const ubah = (kunci: string, nilai: string) => setFormVerifikasi((lama) => ({ ...lama, [kunci]: nilai }));

    const pilihProvinsi = async (kode: string) => {
        setFormVerifikasi((lama) => ({ ...lama, provinsi: kode, kabupaten: '', kecamatan: '', desa: '' }));
        setKabupatenList([]);
        setKecamatanList([]);
        setDesaList([]);
        const w = provinsi.find((p) => p.code === kode);
        if (w) setKabupatenList(await ambilJson<Wilayah[]>(`/pasien/kabupaten/${w.id}`).catch(() => []));
    };

    const pilihKabupaten = async (kode: string) => {
        setFormVerifikasi((lama) => ({ ...lama, kabupaten: kode, kecamatan: '', desa: '' }));
        setKecamatanList([]);
        setDesaList([]);
        const w = kabupatenList.find((k) => k.code === kode);
        if (w) setKecamatanList(await ambilJson<Wilayah[]>(`/pasien/kecamatan/${w.id}`).catch(() => []));
    };

    const pilihKecamatan = async (kode: string) => {
        setFormVerifikasi((lama) => ({ ...lama, kecamatan: kode, desa: '' }));
        setDesaList([]);
        const w = kecamatanList.find((k) => k.code === kode);
        if (w) setDesaList(await ambilJson<Wilayah[]>(`/pasien/desa/${w.id}`).catch(() => []));
    };

    const simpanVerifikasi = () => {
        if (!verifikasiPasien) return;
        const data = new FormData();
        data.append('nomor_rm', verifikasiPasien.no_rm);
        for (const [kunci, nilai] of Object.entries(formVerifikasi)) data.append(kunci, nilai);
        data.append('aktif_penjamin_2', aktif2 ? '1' : '0');
        data.append('aktif_penjamin_3', aktif3 ? '1' : '0');
        if (fotoVerifikasi) data.append('profile_image', fotoVerifikasi);

        setMengirimVerifikasi(true);
        setGalatVerifikasi({});
        router.post('/pasien/verifikasi', data, {
            forceFormData: true,
            preserveScroll: true,
            onSuccess: () => setVerifikasiPasien(null),
            onError: (galat) => setGalatVerifikasi(galat),
            onFinish: () => setMengirimVerifikasi(false),
        });
    };

    const pilihan = (daftar: { id: number; nama?: string; name?: string }[], labelKosong: string = s.pilih) => (
        <>
            <option value="">{labelKosong}</option>
            {daftar.map((o) => (
                <option key={o.id} value={o.id}>
                    {o.nama ?? o.name}
                </option>
            ))}
        </>
    );

    return (
        <AppLayout>
            <Flash />
            <div className="flex flex-wrap items-end justify-between gap-3">
                <div>
                    <h1 className="mt-2 text-2xl font-bold">{s.pasien}</h1>
                    <p className="mt-1 text-sm text-stone-500">{isi(s.jumlahData, { n: pasiensData.total })}</p>
                </div>
                <button type="button" className={btnPrimary} onClick={() => setTambahTerbuka(true)}>
                    <i className="fa-solid fa-user-plus" aria-hidden="true" />
                    {s.tambahPasien}
                </button>
            </div>

            <div className="mt-4 grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
                <KartuStatistik
                    label={s.totalPasien}
                    nilai={pasienall}
                    ikon="fa-solid fa-users"
                    wadahIkon="bg-teal-50 text-teal-700 dark:bg-teal-900/40 dark:text-teal-200"
                    locale={locale}
                />
                <KartuStatistik
                    label={s.pasienTerverifikasi}
                    nilai={pasienallold}
                    ikon="fa-solid fa-user-check"
                    wadahIkon="bg-sky-50 text-sky-700 dark:bg-sky-900/40 dark:text-sky-200"
                    locale={locale}
                />
                <KartuStatistik
                    label={s.pasienBaruBulanIni}
                    nilai={pasienallnewnow}
                    ikon="fa-solid fa-user-plus"
                    wadahIkon="bg-blue-50 text-blue-700 dark:bg-blue-900/40 dark:text-blue-200"
                    locale={locale}
                />
                <KartuStatistik
                    label={s.pasienBelumVerifikasi}
                    nilai={pasiennoverif}
                    ikon="fa-solid fa-user-clock"
                    wadahIkon="bg-amber-50 text-amber-700 dark:bg-amber-900/40 dark:text-amber-200"
                    locale={locale}
                />
            </div>

            <section className="mt-4 overflow-x-auto rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <div className="flex flex-wrap items-center gap-x-4 gap-y-2 border-b border-stone-100 px-4 py-3 dark:border-stone-800">
                    <div className="relative w-full max-w-sm">
                        <i
                            className="fa-solid fa-magnifying-glass pointer-events-none absolute top-1/2 left-3 -translate-y-1/2 text-stone-400 text-base"
                            aria-hidden="true"
                        />
                        <input
                            ref={refCari}
                            value={kataCari}
                            onChange={(e) => {
                                const nilai = e.target.value;
                                setKataCari(nilai);
                                window.clearTimeout(timerCari.current);
                                timerCari.current = window.setTimeout(() => bukaSaringan(nilai, statusSaring), 300);
                            }}
                            placeholder={s.cariPasien}
                            aria-label={s.cariPasien}
                            className={inputCls}
                            style={{ paddingLeft: '2.25rem', paddingRight: kataCari ? '2rem' : undefined }}
                        />
                        {kataCari ? (
                            <button
                                type="button"
                                onClick={() => {
                                    window.clearTimeout(timerCari.current);
                                    setKataCari('');
                                    bukaSaringan('', statusSaring);
                                }}
                                aria-label={s.tutup}
                                title={s.tutup}
                                className="absolute top-1/2 right-2 -translate-y-1/2 cursor-pointer rounded p-0.5 text-stone-400 hover:text-stone-700 dark:hover:text-stone-200"
                            >
                                <i className="fa-solid fa-xmark" aria-hidden="true" />
                            </button>
                        ) : null}
                    </div>
                    <label className="flex items-center gap-2 text-xs font-medium whitespace-nowrap text-stone-500">
                        {s.status}
                        <select
                            value={statusSaring}
                            onChange={(e) => {
                                setStatusSaring(e.target.value);
                                bukaSaringan(kataCari, e.target.value);
                            }}
                            aria-label={s.status}
                            className={`${inputCls} w-auto`}
                        >
                            <option value="">{s.semua}</option>
                            <option value="2">{s.statusTerverifikasi}</option>
                            <option value="1">{s.statusBelum}</option>
                        </select>
                    </label>
                    <label className="flex items-center gap-2 text-xs font-medium whitespace-nowrap text-stone-500">
                        {s.barisPerHalaman}
                        <select
                            value={perHalaman}
                            onChange={(e) => {
                                const jumlah = Number(e.target.value);
                                setPerHalaman(jumlah);
                                bukaSaringan(kataCari, statusSaring, jumlah);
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
                        {isi(s.jumlahData, { n: pasiensData.total })}
                    </span>
                </div>
                <table className="w-full text-left text-sm">
                    <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                        <tr>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.nomorRm}
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.nama}
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.noBpjs}
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.tanggalLahir}
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.status}
                            </th>
                            <th className="px-4 py-3 text-right text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.aksi}
                            </th>
                        </tr>
                    </thead>
                    <tbody className="[&>tr:nth-child(even)]:bg-stone-50/60 dark:[&>tr:nth-child(even)]:bg-stone-800/40">
                        {pasiensData.data.map((p) => {
                            const terverifikasi = p.verifikasi === 2;
                            return (
                                <tr
                                    key={p.id}
                                    className="border-b border-stone-100 transition-colors last:border-0 hover:bg-stone-100/80 dark:border-stone-800 dark:hover:bg-stone-800/70"
                                >
                                    <td className="px-4 py-3 font-mono text-xs whitespace-nowrap">{p.no_rm}</td>
                                    <td className="px-4 py-3">
                                        <div className="flex items-center gap-2.5">
                                            <span className="flex size-9 shrink-0 items-center justify-center rounded-full bg-teal-700 text-[11px] font-bold text-white">
                                                {inisial(p.nama)}
                                            </span>
                                            <div className="min-w-0">
                                                <p className="truncate font-medium text-stone-900 dark:text-stone-100">
                                                    {p.nama}
                                                </p>
                                                <p className="truncate text-xs text-stone-500">
                                                    {p.nik ? `NIK ${p.nik}` : '—'}
                                                </p>
                                            </div>
                                        </div>
                                    </td>
                                    <td className="px-4 py-3 whitespace-nowrap">{p.no_bpjs || '—'}</td>
                                    <td className="px-4 py-3 whitespace-nowrap">
                                        {formatTanggal(p.tanggal_lahir, locale)}
                                    </td>
                                    <td className="px-4 py-3 whitespace-nowrap">
                                        <span
                                            className={`inline-flex items-center gap-1.5 rounded-full px-2.5 py-1 text-xs font-medium ${
                                                terverifikasi
                                                    ? 'bg-emerald-50 text-emerald-700 dark:bg-emerald-900/40 dark:text-emerald-200'
                                                    : 'bg-amber-50 text-amber-700 dark:bg-amber-900/40 dark:text-amber-200'
                                            }`}
                                        >
                                            <i
                                                className={`fa-solid ${
                                                    terverifikasi ? 'fa-circle-check' : 'fa-hourglass-half'
                                                }`}
                                                aria-hidden="true"
                                            />
                                            {terverifikasi ? s.statusTerverifikasi : s.statusBelum}
                                        </span>
                                    </td>
                                    <td className="px-4 py-3 text-right whitespace-nowrap">
                                        <div className="flex justify-end gap-2">
                                            <Link
                                                href={`/pasien/riwayat/${encodeURIComponent(p.no_rm)}`}
                                                className="rounded-md border border-stone-300 bg-white px-3 py-1.5 text-xs font-medium text-stone-700 shadow-sm hover:bg-stone-50 dark:border-stone-700 dark:bg-stone-800 dark:text-stone-200 dark:hover:bg-stone-700"
                                            >
                                                <i
                                                    className="fa-solid fa-clock-rotate-left mr-1.5"
                                                    aria-hidden="true"
                                                />
                                                {s.riwayat}
                                            </Link>
                                            <button
                                                type="button"
                                                className="rounded-md bg-gradient-to-r from-teal-600 to-cyan-600 px-3 py-1.5 text-xs font-semibold text-white shadow-md shadow-teal-600/30 hover:from-teal-700 hover:to-cyan-700"
                                                onClick={() => bukaVerifikasi(p)}
                                            >
                                                <i className="fa-solid fa-user-check mr-1.5" aria-hidden="true" />
                                                {terverifikasi ? s.verifikasi : s.lengkapiData}
                                            </button>
                                        </div>
                                    </td>
                                </tr>
                            );
                        })}
                        {pasiensData.data.length === 0 ? (
                            <tr>
                                <td colSpan={6} className="px-4 py-10 text-center text-stone-500">
                                    <i
                                        className="fa-solid fa-hospital-user mb-3 block text-stone-300 text-4xl dark:text-stone-600"
                                        aria-hidden="true"
                                    />
                                    {s.belumAdaPasien}
                                </td>
                            </tr>
                        ) : null}
                    </tbody>
                </table>
                <div className="flex flex-wrap items-center justify-between gap-2 border-t border-stone-200 px-4 py-3 text-sm text-stone-600 dark:border-stone-800 dark:text-stone-300">
                    <span>
                        {isi(s.halamanDari, {
                            a: pasiensData.current_page,
                            b: pasiensData.last_page,
                            n: pasiensData.total,
                        })}
                    </span>
                    <span className="flex gap-1.5">
                        <NomorHalaman
                            aktif={pasiensData.current_page}
                            total={pasiensData.last_page}
                            onPilih={(n) => router.visit(urlHalaman(n))}
                        />
                    </span>
                </div>
            </section>

            {tambahTerbuka ? (
                <div
                    className="fixed inset-0 z-50 flex items-center justify-center bg-black/40 px-4 py-4"
                    onMouseDown={(e) => {
                        if (e.target === e.currentTarget) setTambahTerbuka(false);
                    }}
                >
                    <div
                        role="dialog"
                        aria-modal="true"
                        aria-label={s.tambahPasien}
                        className="flex max-h-[calc(100vh-2rem)] w-full max-w-2xl flex-col overflow-hidden rounded-xl bg-white shadow-2xl dark:bg-stone-900"
                    >
                        <div className="flex items-center justify-between gap-3 border-b border-stone-100 px-5 py-4 dark:border-stone-800">
                            <h2 className="font-semibold">{s.tambahPasien}</h2>
                            <button
                                type="button"
                                onClick={() => setTambahTerbuka(false)}
                                aria-label={s.tutup}
                                className="cursor-pointer rounded-md p-1 text-stone-400 hover:bg-stone-50 hover:text-stone-700 dark:hover:bg-stone-800"
                            >
                                <i className="fa-solid fa-xmark text-xl" aria-hidden="true" />
                            </button>
                        </div>
                        <Form
                            action="/pasien/store"
                            method="post"
                            className="flex min-h-0 flex-col"
                            onSuccess={() => setTambahTerbuka(false)}
                        >
                            {({ errors, processing }) => (
                                <>
                                    <div className="grid gap-4 overflow-y-auto px-5 py-4 sm:grid-cols-2">
                                        <Field label={s.nama} error={errors.nama}>
                                            <input name="nama" required className={inputCls} />
                                        </Field>
                                        <Field label={s.nik} error={errors.nik}>
                                            <input name="nik" maxLength={20} className={inputCls} />
                                        </Field>
                                        <Field label={s.noBpjs} error={errors.no_bpjs}>
                                            <input name="no_bpjs" maxLength={20} className={inputCls} />
                                        </Field>
                                        <Field label={s.tanggalLahir} error={errors.tgl_lahir}>
                                            <input name="tgl_lahir" type="date" required className={inputCls} />
                                        </Field>
                                        <Field label={s.jenisKelamin} error={errors.kelamin}>
                                            <select name="kelamin" required defaultValue="" className={inputCls}>
                                                {pilihan(kelamin)}
                                            </select>
                                        </Field>
                                        <Field label={s.telepon} error={errors.telepon}>
                                            <input name="telepon" maxLength={20} className={inputCls} />
                                        </Field>
                                        <Field label={s.navGolonganDarah} error={errors.goldar}>
                                            <select name="goldar" defaultValue="" className={inputCls}>
                                                <option value="">{s.pilih}</option>
                                                {goldar.map((g) => (
                                                    <option key={g.id} value={g.id}>
                                                        {g.nama} {g.rhesus}
                                                    </option>
                                                ))}
                                            </select>
                                        </Field>
                                        <Field label={s.navPernikahan} error={errors.pernikahan}>
                                            <select name="pernikahan" defaultValue="" className={inputCls}>
                                                {pilihan(pernikahan)}
                                            </select>
                                        </Field>
                                        <div className="sm:col-span-2">
                                            <Field label={s.alamat} error={errors.alamat}>
                                                <textarea name="alamat" rows={3} className={inputCls} />
                                            </Field>
                                        </div>
                                        <div className="sm:col-span-2">
                                            <Field label={s.foto} error={errors.foto} hint="JPG/PNG, maks. 2 MB.">
                                                <input
                                                    name="foto"
                                                    type="file"
                                                    accept="image/*"
                                                    className={`${inputCls} file:mr-3 file:rounded file:border-0 file:bg-stone-100 file:px-3 file:py-1 file:text-sm file:font-medium`}
                                                />
                                            </Field>
                                        </div>
                                    </div>
                                    <div className="flex items-center justify-end gap-2 border-t border-stone-100 px-5 py-4 dark:border-stone-800">
                                        <button type="submit" className={btnPrimary} disabled={processing}>
                                            {processing ? s.menyimpan : s.tambah}
                                        </button>
                                        <button
                                            type="button"
                                            className={btnSecondary}
                                            onClick={() => setTambahTerbuka(false)}
                                        >
                                            {s.batal}
                                        </button>
                                    </div>
                                </>
                            )}
                        </Form>
                    </div>
                </div>
            ) : null}

            {verifikasiPasien ? (
                <div
                    className="fixed inset-0 z-50 flex items-center justify-center bg-black/40 px-4 py-4"
                    onMouseDown={(e) => {
                        if (e.target === e.currentTarget) setVerifikasiPasien(null);
                    }}
                >
                    <div
                        role="dialog"
                        aria-modal="true"
                        aria-label={s.verifikasi}
                        className="flex max-h-[calc(100vh-2rem)] w-full max-w-5xl flex-col overflow-hidden rounded-xl bg-white shadow-2xl dark:bg-stone-900"
                    >
                        <div className="flex items-center justify-between gap-3 border-b border-stone-100 px-5 py-4 dark:border-stone-800">
                            <div>
                                <h2 className="font-semibold">{s.verifikasi}</h2>
                                <p className="text-xs text-stone-500">
                                    {verifikasiPasien.no_rm} · {verifikasiPasien.nama}
                                </p>
                            </div>
                            <button
                                type="button"
                                onClick={() => setVerifikasiPasien(null)}
                                aria-label={s.tutup}
                                className="cursor-pointer rounded-md p-1 text-stone-400 hover:bg-stone-50 hover:text-stone-700 dark:hover:bg-stone-800"
                            >
                                <i className="fa-solid fa-xmark text-xl" aria-hidden="true" />
                            </button>
                        </div>

                        <div className="min-h-0 flex-1 space-y-6 overflow-y-auto px-5 py-4">
                            <section>
                                <h3 className="mb-3 flex items-center gap-2 text-sm font-semibold text-stone-800 dark:text-stone-100">
                                    <i className="fa-solid fa-id-card text-teal-600" aria-hidden="true" />
                                    {s.dataPribadi}
                                </h3>
                                <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
                                    <Field label={s.nama} error={galatVerifikasi.nama}>
                                        <input
                                            value={formVerifikasi.nama ?? ''}
                                            onChange={(e) => ubah('nama', e.target.value)}
                                            className={inputCls}
                                        />
                                    </Field>
                                    <Field label={s.nik} error={galatVerifikasi.nik}>
                                        <input
                                            value={formVerifikasi.nik ?? ''}
                                            onChange={(e) => ubah('nik', e.target.value)}
                                            className={inputCls}
                                        />
                                    </Field>
                                    <Field label={s.tempatLahir} error={galatVerifikasi.tempat_lahir}>
                                        <input
                                            value={formVerifikasi.tempat_lahir ?? ''}
                                            onChange={(e) => ubah('tempat_lahir', e.target.value)}
                                            className={inputCls}
                                        />
                                    </Field>
                                    <Field label={s.tanggalLahir} error={galatVerifikasi.tanggal_lahir}>
                                        <input
                                            type="date"
                                            value={formVerifikasi.tanggal_lahir ?? ''}
                                            onChange={(e) => ubah('tanggal_lahir', e.target.value)}
                                            className={inputCls}
                                        />
                                    </Field>
                                    <Field label={s.jenisKelamin} error={galatVerifikasi.seks}>
                                        <select
                                            value={formVerifikasi.seks ?? ''}
                                            onChange={(e) => ubah('seks', e.target.value)}
                                            className={inputCls}
                                        >
                                            {pilihan(kelamin)}
                                        </select>
                                    </Field>
                                    <Field label={s.navGolonganDarah} error={galatVerifikasi.goldar}>
                                        <select
                                            value={formVerifikasi.goldar ?? ''}
                                            onChange={(e) => ubah('goldar', e.target.value)}
                                            className={inputCls}
                                        >
                                            <option value="">{s.pilih}</option>
                                            {goldar.map((g) => (
                                                <option key={g.id} value={g.id}>
                                                    {g.nama} {g.rhesus}
                                                </option>
                                            ))}
                                        </select>
                                    </Field>
                                    <Field label={s.navPernikahan} error={galatVerifikasi.pernikahan}>
                                        <select
                                            value={formVerifikasi.pernikahan ?? ''}
                                            onChange={(e) => ubah('pernikahan', e.target.value)}
                                            className={inputCls}
                                        >
                                            {pilihan(pernikahan)}
                                        </select>
                                    </Field>
                                    <Field label={s.navAgama} error={galatVerifikasi.agama}>
                                        <select
                                            value={formVerifikasi.agama ?? ''}
                                            onChange={(e) => ubah('agama', e.target.value)}
                                            className={inputCls}
                                        >
                                            {pilihan(agama)}
                                        </select>
                                    </Field>
                                    <Field label={s.navPendidikan} error={galatVerifikasi.pendidikan}>
                                        <select
                                            value={formVerifikasi.pendidikan ?? ''}
                                            onChange={(e) => ubah('pendidikan', e.target.value)}
                                            className={inputCls}
                                        >
                                            {pilihan(pendidikan)}
                                        </select>
                                    </Field>
                                    <Field label={s.navPekerjaan} error={galatVerifikasi.status_kerja}>
                                        <select
                                            value={formVerifikasi.status_kerja ?? ''}
                                            onChange={(e) => ubah('status_kerja', e.target.value)}
                                            className={inputCls}
                                        >
                                            <option value="">{s.pilih}</option>
                                            {pekerjaan.map((p) => (
                                                <option key={p.id} value={p.id}>
                                                    {p.name}
                                                </option>
                                            ))}
                                        </select>
                                    </Field>
                                    <Field label={s.kewarganegaraan} error={galatVerifikasi.kewarganegaraan}>
                                        <select
                                            value={formVerifikasi.kewarganegaraan ?? 'WNI'}
                                            onChange={(e) => ubah('kewarganegaraan', e.target.value)}
                                            className={inputCls}
                                        >
                                            <option value="WNI">WNI</option>
                                            <option value="WNA">WNA</option>
                                        </select>
                                    </Field>
                                    <Field label={s.navSuku} error={galatVerifikasi.suku}>
                                        <select
                                            value={formVerifikasi.suku ?? ''}
                                            onChange={(e) => ubah('suku', e.target.value)}
                                            className={inputCls}
                                        >
                                            {pilihan(suku)}
                                        </select>
                                    </Field>
                                    <Field label={s.navBangsa} error={galatVerifikasi.bangsa}>
                                        <select
                                            value={formVerifikasi.bangsa ?? ''}
                                            onChange={(e) => ubah('bangsa', e.target.value)}
                                            className={inputCls}
                                        >
                                            {pilihan(bangsa)}
                                        </select>
                                    </Field>
                                    <Field label={s.navBahasa} error={galatVerifikasi.bahasa}>
                                        <select
                                            value={formVerifikasi.bahasa ?? ''}
                                            onChange={(e) => ubah('bahasa', e.target.value)}
                                            className={inputCls}
                                        >
                                            {pilihan(bahasa)}
                                        </select>
                                    </Field>
                                    <Field label={s.telepon} error={galatVerifikasi.telepon}>
                                        <input
                                            value={formVerifikasi.telepon ?? ''}
                                            onChange={(e) => ubah('telepon', e.target.value)}
                                            className={inputCls}
                                        />
                                    </Field>
                                </div>
                            </section>

                            <section>
                                <h3 className="mb-3 flex items-center gap-2 text-sm font-semibold text-stone-800 dark:text-stone-100">
                                    <i className="fa-solid fa-location-dot text-teal-600" aria-hidden="true" />
                                    {s.alamat}
                                </h3>
                                <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
                                    <Field label={s.provinsi} error={galatVerifikasi.provinsi}>
                                        <select
                                            value={formVerifikasi.provinsi ?? ''}
                                            onChange={(e) => void pilihProvinsi(e.target.value)}
                                            className={inputCls}
                                        >
                                            <option value="">{s.pilih}</option>
                                            {provinsi.map((w) => (
                                                <option key={w.id} value={w.code}>
                                                    {w.name}
                                                </option>
                                            ))}
                                        </select>
                                    </Field>
                                    <Field label={s.kabupaten} error={galatVerifikasi.kabupaten}>
                                        <select
                                            value={formVerifikasi.kabupaten ?? ''}
                                            onChange={(e) => void pilihKabupaten(e.target.value)}
                                            disabled={kabupatenList.length === 0}
                                            className={inputCls}
                                        >
                                            {pilihan(kabupatenList)}
                                        </select>
                                    </Field>
                                    <Field label={s.kecamatan} error={galatVerifikasi.kecamatan}>
                                        <select
                                            value={formVerifikasi.kecamatan ?? ''}
                                            onChange={(e) => void pilihKecamatan(e.target.value)}
                                            disabled={kecamatanList.length === 0}
                                            className={inputCls}
                                        >
                                            {pilihan(kecamatanList)}
                                        </select>
                                    </Field>
                                    <Field label={s.desa} error={galatVerifikasi.desa}>
                                        <select
                                            value={formVerifikasi.desa ?? ''}
                                            onChange={(e) => ubah('desa', e.target.value)}
                                            disabled={desaList.length === 0}
                                            className={inputCls}
                                        >
                                            {pilihan(desaList)}
                                        </select>
                                    </Field>
                                    <Field label={s.rt} error={galatVerifikasi.rt}>
                                        <input
                                            value={formVerifikasi.rt ?? ''}
                                            onChange={(e) => ubah('rt', e.target.value)}
                                            className={inputCls}
                                        />
                                    </Field>
                                    <Field label={s.rw} error={galatVerifikasi.rw}>
                                        <input
                                            value={formVerifikasi.rw ?? ''}
                                            onChange={(e) => ubah('rw', e.target.value)}
                                            className={inputCls}
                                        />
                                    </Field>
                                    <Field label={s.kodePos} error={galatVerifikasi.kode_pos}>
                                        <input
                                            value={formVerifikasi.kode_pos ?? ''}
                                            onChange={(e) => ubah('kode_pos', e.target.value)}
                                            className={inputCls}
                                        />
                                    </Field>
                                    <div className="sm:col-span-2 lg:col-span-4">
                                        <Field label={s.alamat} error={galatVerifikasi.alamat}>
                                            <textarea
                                                rows={2}
                                                value={formVerifikasi.alamat ?? ''}
                                                onChange={(e) => ubah('alamat', e.target.value)}
                                                className={inputCls}
                                            />
                                        </Field>
                                    </div>
                                </div>
                            </section>

                            <section>
                                <h3 className="mb-3 flex items-center gap-2 text-sm font-semibold text-stone-800 dark:text-stone-100">
                                    <i className="fa-solid fa-shield-heart text-teal-600" aria-hidden="true" />
                                    {s.dataBpjs}
                                </h3>
                                <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
                                    <Field label={s.noBpjs} error={galatVerifikasi.noka}>
                                        <input
                                            value={formVerifikasi.noka ?? ''}
                                            onChange={(e) => ubah('noka', e.target.value)}
                                            className={inputCls}
                                        />
                                    </Field>
                                    <Field label={s.noIhs} error={galatVerifikasi.noihs}>
                                        <input
                                            value={formVerifikasi.noihs ?? ''}
                                            onChange={(e) => ubah('noihs', e.target.value)}
                                            className={inputCls}
                                        />
                                    </Field>
                                    <Field label={s.jenisKartu} error={galatVerifikasi.jenis_kartu}>
                                        <input
                                            value={formVerifikasi.jenis_kartu ?? ''}
                                            onChange={(e) => ubah('jenis_kartu', e.target.value)}
                                            className={inputCls}
                                        />
                                    </Field>
                                    <Field label={s.kelas} error={galatVerifikasi.kelas}>
                                        <input
                                            value={formVerifikasi.kelas ?? ''}
                                            onChange={(e) => ubah('kelas', e.target.value)}
                                            className={inputCls}
                                        />
                                    </Field>
                                    <Field label={s.provide} error={galatVerifikasi.provide}>
                                        <input
                                            value={formVerifikasi.provide ?? ''}
                                            onChange={(e) => ubah('provide', e.target.value)}
                                            className={inputCls}
                                        />
                                    </Field>
                                    <Field label={s.kodeProvide} error={galatVerifikasi.kodeprovide}>
                                        <input
                                            value={formVerifikasi.kodeprovide ?? ''}
                                            onChange={(e) => ubah('kodeprovide', e.target.value)}
                                            className={inputCls}
                                        />
                                    </Field>
                                    <Field label={s.hubunganKeluarga} error={galatVerifikasi.hubungan_keluarga}>
                                        <input
                                            value={formVerifikasi.hubungan_keluarga ?? ''}
                                            onChange={(e) => ubah('hubungan_keluarga', e.target.value)}
                                            className={inputCls}
                                        />
                                    </Field>
                                    <Field label={s.tglExpBpjs} error={galatVerifikasi.tgl_exp_bpjs}>
                                        <input
                                            type="date"
                                            value={formVerifikasi.tgl_exp_bpjs ?? ''}
                                            onChange={(e) => ubah('tgl_exp_bpjs', e.target.value)}
                                            className={inputCls}
                                        />
                                    </Field>
                                </div>
                            </section>

                            <section>
                                <h3 className="mb-3 flex items-center gap-2 text-sm font-semibold text-stone-800 dark:text-stone-100">
                                    <i className="fa-solid fa-handshake text-teal-600" aria-hidden="true" />
                                    {s.penjaminTambahan}
                                </h3>
                                <div className="grid gap-4 sm:grid-cols-2">
                                    <div className="rounded-lg border border-stone-200 p-3 dark:border-stone-800">
                                        <label className="mb-2 flex items-center gap-2 text-sm font-medium">
                                            <input
                                                type="checkbox"
                                                checked={aktif2}
                                                onChange={(e) => setAktif2(e.target.checked)}
                                                className="size-4 accent-teal-600"
                                            />
                                            {s.penjamin2}
                                        </label>
                                        {aktif2 ? (
                                            <div className="grid gap-3 sm:grid-cols-2">
                                                <Field label={s.asuransi} error={galatVerifikasi.penjamin_2}>
                                                    <select
                                                        value={formVerifikasi.penjamin_2 ?? ''}
                                                        onChange={(e) => ubah('penjamin_2', e.target.value)}
                                                        className={inputCls}
                                                    >
                                                        {pilihan(asuransi)}
                                                    </select>
                                                </Field>
                                                <Field label={s.nomor} error={galatVerifikasi.penjamin_2_info}>
                                                    <input
                                                        value={formVerifikasi.penjamin_2_info ?? ''}
                                                        onChange={(e) => ubah('penjamin_2_info', e.target.value)}
                                                        className={inputCls}
                                                    />
                                                </Field>
                                            </div>
                                        ) : null}
                                    </div>
                                    <div className="rounded-lg border border-stone-200 p-3 dark:border-stone-800">
                                        <label className="mb-2 flex items-center gap-2 text-sm font-medium">
                                            <input
                                                type="checkbox"
                                                checked={aktif3}
                                                onChange={(e) => setAktif3(e.target.checked)}
                                                className="size-4 accent-teal-600"
                                            />
                                            {s.penjamin3}
                                        </label>
                                        {aktif3 ? (
                                            <div className="grid gap-3 sm:grid-cols-2">
                                                <Field label={s.asuransi} error={galatVerifikasi.penjamin_3}>
                                                    <select
                                                        value={formVerifikasi.penjamin_3 ?? ''}
                                                        onChange={(e) => ubah('penjamin_3', e.target.value)}
                                                        className={inputCls}
                                                    >
                                                        {pilihan(asuransi)}
                                                    </select>
                                                </Field>
                                                <Field label={s.nomor} error={galatVerifikasi.penjamin_3_info}>
                                                    <input
                                                        value={formVerifikasi.penjamin_3_info ?? ''}
                                                        onChange={(e) => ubah('penjamin_3_info', e.target.value)}
                                                        className={inputCls}
                                                    />
                                                </Field>
                                            </div>
                                        ) : null}
                                    </div>
                                </div>
                            </section>

                            <section>
                                <Field label={s.foto} error={galatVerifikasi.profile_image} hint="JPG/PNG, maks. 2 MB.">
                                    <input
                                        type="file"
                                        accept="image/*"
                                        onChange={(e) => setFotoVerifikasi(e.target.files?.[0] ?? null)}
                                        className={`${inputCls} file:mr-3 file:rounded file:border-0 file:bg-stone-100 file:px-3 file:py-1 file:text-sm file:font-medium`}
                                    />
                                </Field>
                            </section>
                        </div>

                        <div className="flex items-center justify-end gap-2 border-t border-stone-100 px-5 py-4 dark:border-stone-800">
                            <button
                                type="button"
                                className={btnPrimary}
                                onClick={simpanVerifikasi}
                                disabled={mengirimVerifikasi}
                            >
                                {mengirimVerifikasi ? s.menyimpan : s.simpanVerifikasi}
                            </button>
                            <button type="button" className={btnSecondary} onClick={() => setVerifikasiPasien(null)}>
                                {s.batal}
                            </button>
                        </div>
                    </div>
                </div>
            ) : null}
        </AppLayout>
    );
}
