import { Link, usePage } from '@inertiajs/react';

import { kamus } from '../../../bahasa';
import AppLayout from '../../../layouts/AppLayout';
import type { SharedProps } from '../../../types';

interface PasienRingkas {
    id: number;
    no_rm: string;
    nik: string | null;
    nama: string;
    tanggal_lahir: string | null;
    seks: string | null;
    telepon: string | null;
    alamat: string | null;
}

interface SoapDetail {
    tipe_soap: string;
    content: string;
}

interface Entri {
    id: number;
    nomor_register: string;
    tanggal_waktu: string | null;
    profesi: string;
    aksi: string | null;
    nama_dokter: string | null;
    nama_perawat: string | null;
    nama_klinik: string | null;
    soap_details: SoapDetail[];
    history: unknown;
    data: unknown;
}

interface Props {
    pasien: PasienRingkas;
    entries: Entri[];
}

function inisial(nama: string): string {
    return nama
        .split(' ')
        .map((kata) => kata[0])
        .filter(Boolean)
        .slice(0, 2)
        .join('')
        .toUpperCase();
}

function umur(tanggalLahir: string | null): number | null {
    if (!tanggalLahir) return null;
    const lahir = new Date(`${tanggalLahir.slice(0, 10)}T00:00:00`);
    if (Number.isNaN(lahir.getTime())) return null;
    const sekarang = new Date();
    let hasil = sekarang.getFullYear() - lahir.getFullYear();
    const selisihBulan = sekarang.getMonth() - lahir.getMonth();
    if (selisihBulan < 0 || (selisihBulan === 0 && sekarang.getDate() < lahir.getDate())) hasil--;
    return hasil;
}

function labelKelamin(seks: string | null, s: (typeof kamus)[keyof typeof kamus]): string {
    if (seks === '1') return s.lakiLaki;
    if (seks === '2') return s.perempuan;
    return '—';
}

export default function RiwayatPasien() {
    const { pasien, entries, tampilan } = usePage<SharedProps & Props>().props;
    const s = kamus[tampilan.bahasa];
    const locale = tampilan.bahasa === 'en' ? 'en-US' : 'id-ID';
    const usia = umur(pasien.tanggal_lahir);

    const formatTanggal = (nilai: string | null) => {
        if (!nilai) return '—';
        const tanggal = new Date(nilai.length <= 10 ? `${nilai}T00:00:00` : nilai);
        if (Number.isNaN(tanggal.getTime())) return nilai;
        return tanggal.toLocaleDateString(locale, { day: '2-digit', month: 'long', year: 'numeric' });
    };

    const formatWaktu = (nilai: string | null) => {
        if (!nilai) return '—';
        const tanggal = new Date(nilai);
        if (Number.isNaN(tanggal.getTime())) return nilai;
        return tanggal.toLocaleString(locale, {
            day: '2-digit',
            month: 'short',
            year: 'numeric',
            hour: '2-digit',
            minute: '2-digit',
        });
    };

    return (
        <AppLayout>
            <div className="flex flex-wrap items-center justify-between gap-3">
                <div>
                    <Link
                        href="/pasien"
                        className="inline-flex items-center gap-1.5 text-sm font-medium text-teal-700 hover:text-teal-800 dark:text-teal-300 dark:hover:text-teal-200"
                    >
                        <i className="fa-solid fa-arrow-left" aria-hidden="true" />
                        {s.kembaliKePasien}
                    </Link>
                    <h1 className="mt-2 text-2xl font-bold">{s.riwayatPasien}</h1>
                </div>
            </div>

            <section className="mt-4 overflow-hidden rounded-xl border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <div className="h-1.5 bg-gradient-to-r from-teal-700 via-teal-500 to-cyan-500" />
                <div className="flex flex-wrap items-center gap-4 px-5 py-5">
                    <span className="flex size-14 shrink-0 items-center justify-center rounded-full bg-teal-700 text-lg font-bold text-white">
                        {inisial(pasien.nama)}
                    </span>
                    <div className="min-w-0 flex-1">
                        <p className="text-lg font-semibold">{pasien.nama}</p>
                        <p className="text-sm text-stone-500">
                            {s.nomorRm} {pasien.no_rm} · NIK {pasien.nik || '—'}
                        </p>
                    </div>
                    <div className="grid grid-cols-2 gap-x-8 gap-y-1 text-sm sm:grid-cols-4">
                        <div>
                            <p className="text-xs text-stone-500">{s.jenisKelamin}</p>
                            <p className="font-medium">{labelKelamin(pasien.seks, s)}</p>
                        </div>
                        <div>
                            <p className="text-xs text-stone-500">{s.tanggalLahir}</p>
                            <p className="font-medium">{formatTanggal(pasien.tanggal_lahir)}</p>
                        </div>
                        <div>
                            <p className="text-xs text-stone-500">{s.usia}</p>
                            <p className="font-medium">{usia === null ? '—' : `${usia} ${s.tahun}`}</p>
                        </div>
                        <div>
                            <p className="text-xs text-stone-500">{s.telepon}</p>
                            <p className="font-medium">{pasien.telepon || '—'}</p>
                        </div>
                    </div>
                </div>
                {pasien.alamat ? (
                    <p className="border-t border-stone-100 px-5 py-3 text-sm text-stone-600 dark:border-stone-800 dark:text-stone-300">
                        <i className="fa-solid fa-location-dot mr-2 text-teal-600" aria-hidden="true" />
                        {pasien.alamat}
                    </p>
                ) : null}
            </section>

            <section className="mt-4 rounded-xl border border-stone-200 bg-white p-5 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <h2 className="flex items-center gap-2 font-semibold">
                    <i className="fa-solid fa-clock-rotate-left text-teal-600" aria-hidden="true" />
                    {s.riwayatPasien}
                </h2>

                {entries.length === 0 ? (
                    <div className="py-12 text-center text-stone-500">
                        <i
                            className="fa-solid fa-notes-medical mb-3 block text-stone-300 text-4xl dark:text-stone-600"
                            aria-hidden="true"
                        />
                        {s.belumAdaRiwayat}
                    </div>
                ) : (
                    <ol className="mt-5 space-y-5 border-l border-stone-200 pl-5 dark:border-stone-700">
                        {entries.map((e) => {
                            const dokter = e.profesi === 'dokter';
                            return (
                                <li key={e.id} className="relative">
                                    <span
                                        className={`absolute top-1 -left-[31px] flex size-5 items-center justify-center rounded-full ring-4 ring-white dark:ring-stone-900 ${
                                            dokter ? 'bg-sky-600' : 'bg-teal-600'
                                        }`}
                                    >
                                        <i
                                            className={`fa-solid ${dokter ? 'fa-user-doctor' : 'fa-user-nurse'} text-[9px] text-white`}
                                            aria-hidden="true"
                                        />
                                    </span>
                                    <div className="rounded-lg border border-stone-200 bg-stone-50/60 px-4 py-3 dark:border-stone-800 dark:bg-stone-800/40">
                                        <div className="flex flex-wrap items-center gap-2">
                                            <p className="text-sm font-semibold">
                                                {dokter ? e.nama_dokter || s.dokter : e.nama_perawat || s.perawat}
                                            </p>
                                            <span
                                                className={`inline-flex items-center rounded-full px-2 py-0.5 text-[11px] font-medium ${
                                                    dokter
                                                        ? 'bg-sky-50 text-sky-700 dark:bg-sky-900/40 dark:text-sky-200'
                                                        : 'bg-teal-50 text-teal-700 dark:bg-teal-900/40 dark:text-teal-200'
                                                }`}
                                            >
                                                {dokter ? s.dokter : s.perawat}
                                            </span>
                                            {e.aksi === 'tambah' ? (
                                                <span className="inline-flex items-center rounded-full bg-emerald-50 px-2 py-0.5 text-[11px] font-medium text-emerald-700 dark:bg-emerald-900/40 dark:text-emerald-200">
                                                    {s.baru}
                                                </span>
                                            ) : e.aksi === 'edit' ? (
                                                <span className="inline-flex items-center rounded-full bg-amber-50 px-2 py-0.5 text-[11px] font-medium text-amber-700 dark:bg-amber-900/40 dark:text-amber-200">
                                                    {s.diperbarui}
                                                </span>
                                            ) : null}
                                            <span className="ml-auto text-xs text-stone-500">
                                                {formatWaktu(e.tanggal_waktu)}
                                            </span>
                                        </div>
                                        <p className="mt-1 text-xs text-stone-500">
                                            {s.nomorRegister} {e.nomor_register}
                                            {e.nama_klinik ? ` · ${s.klinik} ${e.nama_klinik}` : ''}
                                        </p>
                                        {e.soap_details.length > 0 ? (
                                            <dl className="mt-2 space-y-1 border-t border-stone-200 pt-2 text-sm dark:border-stone-700">
                                                {e.soap_details.map((soap) => (
                                                    <div key={soap.tipe_soap} className="flex gap-2">
                                                        <dt className="w-24 shrink-0 text-xs font-medium text-stone-500">
                                                            {soap.tipe_soap === 'subjective'
                                                                ? s.subjektif
                                                                : soap.tipe_soap === 'objective'
                                                                  ? s.objektif
                                                                  : soap.tipe_soap}
                                                        </dt>
                                                        <dd className="text-stone-700 dark:text-stone-200">
                                                            {soap.content}
                                                        </dd>
                                                    </div>
                                                ))}
                                            </dl>
                                        ) : null}
                                    </div>
                                </li>
                            );
                        })}
                    </ol>
                )}
            </section>
        </AppLayout>
    );
}
