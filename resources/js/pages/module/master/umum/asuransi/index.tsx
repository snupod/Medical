import { Form, router, usePage } from '@inertiajs/react';
import { useRef, useState } from 'react';

import { isi, kamus } from '../../../../../bahasa';
import {
    btnPrimary,
    btnSecondary,
    Field,
    Flash,
    inputCls,
    ModalHapus,
    NomorHalaman,
    usePintasanMaster,
} from '../../../../../components/Controls';
import AppLayout from '../../../../../layouts/AppLayout';
import type { SharedProps } from '../../../../../types';

export interface BarisAsuransi {
    id: number;
    nama: string;
    jenis_asuransi: string;
    bank: string | null;
    no_rekening: string | null;
}

export interface Bank {
    id: number;
    nama: string;
}

interface Props {
    asuransis: BarisAsuransi[];
    banks: Bank[];
}

const ENDPOINT = '/datamaster/umum/asuransi';

const KOLOM_WAJIB = [
    { key: 'nama', label: 'Nama', labelEn: 'Name', type: 'text' },
    { key: 'jenis_asuransi', label: 'Jenis Asuransi', labelEn: 'Insurance Type', type: 'text' },
    { key: 'verif_pasien', label: 'Verifikasi Pasien', labelEn: 'Patient Verification', type: 'text' },
    { key: 'filter_obat', label: 'Filter Obat', labelEn: 'Medication Filter', type: 'text' },
    { key: 'tanggal_mulai', label: 'Tanggal Mulai', labelEn: 'Start Date', type: 'date' },
    { key: 'tanggal_akhir', label: 'Tanggal Akhir', labelEn: 'End Date', type: 'date' },
] as const;

const KOLOM_OPSIONAL = [
    { key: 'kode', label: 'Kode', labelEn: 'Code' },
    { key: 'alamat_asuransi', label: 'Alamat Asuransi', labelEn: 'Insurance Address' },
    { key: 'no_telp_asuransi', label: 'Telepon Asuransi', labelEn: 'Insurance Phone' },
    { key: 'faksimil', label: 'Faksimil', labelEn: 'Facsimile' },
    { key: 'pic', label: 'PIC', labelEn: 'PIC' },
    { key: 'no_telp_pic', label: 'Telepon PIC', labelEn: 'PIC Phone' },
    { key: 'jabatan_pic', label: 'Jabatan PIC', labelEn: 'PIC Position' },
    { key: 'bank', label: 'Bank (teks)', labelEn: 'Bank (text)' },
    { key: 'no_rekening', label: 'No. Rekening', labelEn: 'Account No.' },
] as const;

function Isian({
    banks,
    errors,
    nilai = {},
}: {
    banks: Bank[];
    errors: Record<string, string | undefined>;
    nilai?: Record<string, string | null | undefined>;
}) {
    const bahasa = usePage<SharedProps>().props.tampilan.bahasa;
    const s = kamus[bahasa];
    const labelKolom = (k: { label: string; labelEn: string }) => (bahasa === 'en' ? k.labelEn : k.label);
    return (
        <>
            {KOLOM_WAJIB.map((k) => (
                <Field key={k.key} label={labelKolom(k)} error={errors[k.key]}>
                    <input name={k.key} type={k.type} required defaultValue={nilai[k.key] ?? ''} className={inputCls} />
                </Field>
            ))}
            {KOLOM_OPSIONAL.map((k) => (
                <Field key={k.key} label={labelKolom(k)} error={errors[k.key]}>
                    <input name={k.key} defaultValue={nilai[k.key] ?? ''} className={inputCls} />
                </Field>
            ))}
            <Field label={s.bankDaftar} error={errors.bank_id}>
                <select name="bank_id" defaultValue="" className={inputCls}>
                    <option value="">{s.tidakDipilih}</option>
                    {banks.map((b) => (
                        <option key={b.id} value={b.id}>
                            {b.nama}
                        </option>
                    ))}
                </select>
            </Field>
        </>
    );
}

export default function Asuransi({ asuransis, banks }: Props) {
    const [mengubah, setMengubah] = useState<BarisAsuransi | null>(null);
    const [tambahTerbuka, setTambahTerbuka] = useState(false);
    const [hapusTarget, setHapusTarget] = useState<{ id: number; label: string } | null>(null);
    const s = kamus[usePage<SharedProps>().props.tampilan.bahasa];

    const [kueri, setKueri] = useState('');
    const refCari = useRef<HTMLInputElement>(null);
    usePintasanMaster({
        onTambah: () => setTambahTerbuka(true),
        onEscape: () => {
            setTambahTerbuka(false);
            setMengubah(null);
            setHapusTarget(null);
        },
        refCari,
    });
    const tampilAsuransi = asuransis.filter((a) =>
        [a.nama, a.jenis_asuransi, a.bank ?? '', a.no_rekening ?? ''].some((v) =>
            v.toLowerCase().includes(kueri.trim().toLowerCase()),
        ),
    );
    const [halaman, setHalaman] = useState(1);
    const totalHalaman = Math.max(1, Math.ceil(tampilAsuransi.length / 10));
    const halamanAman = Math.min(halaman, totalHalaman);
    const barisHalaman = tampilAsuransi.slice((halamanAman - 1) * 10, halamanAman * 10);

    const hapus = (a: BarisAsuransi) => {
        setHapusTarget({ id: a.id, label: a.nama });
    };

    return (
        <AppLayout>
            <Flash />
            <h1 className="mt-4 text-2xl font-semibold">{s.asuransi}</h1>

            <section className="mt-4 overflow-x-auto rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <div className="flex flex-wrap items-center gap-3 border-b border-stone-100 px-4 py-3 dark:border-stone-800">
                    <div className="relative w-full max-w-sm">
                        <i
                            className="fa-solid fa-magnifying-glass pointer-events-none absolute top-1/2 left-3 -translate-y-1/2 text-stone-400 text-base"
                            aria-hidden="true"
                        />
                        <input
                            ref={refCari}
                            value={kueri}
                            onChange={(e) => {
                                setKueri(e.target.value);
                                setHalaman(1);
                            }}
                            placeholder={s.cariUmum}
                            aria-label={s.cariUmum}
                            className={inputCls}
                            style={{ paddingLeft: '2.25rem' }}
                        />
                    </div>
                    <span className="ml-auto shrink-0 text-xs text-stone-500">
                        {isi(s.jumlahData, { n: tampilAsuransi.length })}
                    </span>
                    <button type="button" className={`${btnPrimary} shrink-0`} onClick={() => setTambahTerbuka(true)}>
                        {s.tambahAsuransi}
                    </button>
                </div>
                <table className="w-full text-left text-sm">
                    <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                        <tr>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.nama}
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.jenis}
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                Bank
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.noRekening}
                            </th>
                            <th className="px-4 py-3 text-right text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.aksi}
                            </th>
                        </tr>
                    </thead>
                    <tbody className="[&>tr:nth-child(even)]:bg-stone-50/60 dark:[&>tr:nth-child(even)]:bg-stone-800/40">
                        {barisHalaman.map((a) => (
                            <tr
                                key={a.id}
                                className="border-b border-stone-100 transition-colors last:border-0 hover:bg-stone-100/80 dark:border-stone-800 dark:hover:bg-stone-800/70"
                            >
                                <td className="px-4 py-3 font-medium text-stone-900 dark:text-stone-100">{a.nama}</td>
                                <td className="px-4 py-3">{a.jenis_asuransi}</td>
                                <td className="px-4 py-3">{a.bank ?? '-'}</td>
                                <td className="px-4 py-3">{a.no_rekening ?? '-'}</td>
                                <td className="px-4 py-3 text-right whitespace-nowrap">
                                    <div className="flex justify-end gap-2">
                                        <button
                                            type="button"
                                            className="rounded-md border border-stone-300 bg-white px-3 py-1.5 text-xs font-medium text-stone-700 shadow-sm hover:bg-stone-50 dark:border-stone-700 dark:bg-stone-800 dark:text-stone-200 dark:hover:bg-stone-700"
                                            onClick={() => setMengubah(a)}
                                        >
                                            {s.ubah}
                                        </button>
                                        <button
                                            type="button"
                                            className="rounded-md border border-red-200 bg-red-50 px-3 py-1.5 text-xs font-medium text-red-700 hover:bg-red-100 dark:border-red-900/60 dark:bg-red-950/40 dark:text-red-300 dark:hover:bg-red-950/70"
                                            onClick={() => hapus(a)}
                                        >
                                            {s.hapus}
                                        </button>
                                    </div>
                                </td>
                            </tr>
                        ))}
                        {tampilAsuransi.length === 0 ? (
                            <tr>
                                <td colSpan={5} className="px-4 py-6 text-center text-stone-500">
                                    {asuransis.length === 0
                                        ? s.belumAdaAsuransi
                                        : isi(s.tidakAdaHasil, { kueri: kueri.trim() })}
                                </td>
                            </tr>
                        ) : null}
                    </tbody>
                </table>
                <div className="flex items-center justify-between border-t border-stone-200 px-4 py-3 text-sm text-stone-600 dark:border-stone-800 dark:text-stone-300">
                    <span>{isi(s.halamanDari, { a: halamanAman, b: totalHalaman, n: tampilAsuransi.length })}</span>
                    <span className="flex gap-1.5">
                        <button
                            type="button"
                            className="inline-flex items-center justify-center rounded-md border border-stone-300 bg-white p-2 text-stone-700 shadow-sm hover:bg-stone-50 disabled:cursor-not-allowed disabled:opacity-50 dark:border-stone-700 dark:bg-stone-800 dark:text-stone-200 dark:hover:bg-stone-700"
                            disabled={halamanAman <= 1}
                            onClick={() => setHalaman(1)}
                            aria-label={s.keAwal}
                            title={s.keAwal}
                        >
                            <i className="fa-solid fa-angles-left text-sm" aria-hidden="true" />
                        </button>
                        <button
                            type="button"
                            className="inline-flex items-center justify-center rounded-md border border-stone-300 bg-white p-2 text-stone-700 shadow-sm hover:bg-stone-50 disabled:cursor-not-allowed disabled:opacity-50 dark:border-stone-700 dark:bg-stone-800 dark:text-stone-200 dark:hover:bg-stone-700"
                            disabled={halamanAman <= 1}
                            onClick={() => setHalaman((h) => Math.max(1, h - 1))}
                            aria-label={s.sebelumnya}
                            title={s.sebelumnya}
                        >
                            <i className="fa-solid fa-chevron-left text-sm" aria-hidden="true" />
                        </button>
                        <NomorHalaman aktif={halamanAman} total={totalHalaman} onPilih={setHalaman} />
                        <button
                            type="button"
                            className="inline-flex items-center justify-center rounded-md border border-stone-300 bg-white p-2 text-stone-700 shadow-sm hover:bg-stone-50 disabled:cursor-not-allowed disabled:opacity-50 dark:border-stone-700 dark:bg-stone-800 dark:text-stone-200 dark:hover:bg-stone-700"
                            disabled={halamanAman >= totalHalaman}
                            onClick={() => setHalaman((h) => Math.min(totalHalaman, h + 1))}
                            aria-label={s.berikutnya}
                            title={s.berikutnya}
                        >
                            <i className="fa-solid fa-chevron-right text-sm" aria-hidden="true" />
                        </button>
                        <button
                            type="button"
                            className="inline-flex items-center justify-center rounded-md border border-stone-300 bg-white p-2 text-stone-700 shadow-sm hover:bg-stone-50 disabled:cursor-not-allowed disabled:opacity-50 dark:border-stone-700 dark:bg-stone-800 dark:text-stone-200 dark:hover:bg-stone-700"
                            disabled={halamanAman >= totalHalaman}
                            onClick={() => setHalaman(totalHalaman)}
                            aria-label={s.keAkhir}
                            title={s.keAkhir}
                        >
                            <i className="fa-solid fa-angles-right text-sm" aria-hidden="true" />
                        </button>
                    </span>
                </div>
            </section>

            {mengubah ? (
                <div
                    className="fixed inset-0 z-50 flex items-center justify-center bg-black/40 px-4 py-4"
                    onMouseDown={(e) => {
                        if (e.target === e.currentTarget) setMengubah(null);
                    }}
                >
                    <div
                        role="dialog"
                        aria-modal="true"
                        aria-label={s.ubahAsuransi}
                        className="flex max-h-[calc(100vh-2rem)] w-full max-w-2xl flex-col overflow-hidden rounded-xl bg-white shadow-2xl dark:bg-stone-900"
                    >
                        <div className="flex items-center justify-between gap-3 border-b border-stone-100 px-5 py-4 dark:border-stone-800">
                            <h2 className="font-semibold">
                                {s.ubahAsuransi}: {mengubah.nama}
                                <span className="ml-2 text-sm font-normal text-stone-500">{s.catatanUbahAsuransi}</span>
                            </h2>
                            <button
                                type="button"
                                onClick={() => setMengubah(null)}
                                aria-label={s.tutup}
                                className="cursor-pointer rounded-md p-1 text-stone-400 hover:bg-stone-50 hover:text-stone-700 dark:hover:bg-stone-800"
                            >
                                <i className="fa-solid fa-xmark text-xl" aria-hidden="true" />
                            </button>
                        </div>
                        <Form
                            action={`${ENDPOINT}/${mengubah.id}`}
                            method="put"
                            className="flex min-h-0 flex-col"
                            onSuccess={() => setMengubah(null)}
                        >
                            {({ errors, processing }) => (
                                <>
                                    <div className="grid gap-4 overflow-y-auto px-5 py-4 sm:grid-cols-2">
                                        <Isian
                                            banks={banks}
                                            errors={errors}
                                            nilai={{
                                                nama: mengubah.nama,
                                                jenis_asuransi: mengubah.jenis_asuransi,
                                                bank: mengubah.bank,
                                                no_rekening: mengubah.no_rekening,
                                            }}
                                        />
                                    </div>
                                    <div className="flex items-center justify-end gap-2 border-t border-stone-100 px-5 py-4 dark:border-stone-800">
                                        <button type="submit" className={btnPrimary} disabled={processing}>
                                            {processing ? s.menyimpan : s.simpan}
                                        </button>
                                        <button
                                            type="button"
                                            className={btnSecondary}
                                            onClick={() => setMengubah(null)}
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

            <ModalHapus
                terbuka={hapusTarget !== null}
                judul={isi(s.hapusJudul, { judul: `${s.asuransi} ${hapusTarget?.label ?? ''}` })}
                keterangan={s.hapusKeterangan}
                labelBatal={s.batal}
                labelHapus={s.hapus}
                onBatal={() => setHapusTarget(null)}
                onYa={() => {
                    if (hapusTarget)
                        router.delete(`${ENDPOINT}/${hapusTarget.id}`, {
                            preserveScroll: true,
                            onSuccess: () => setHapusTarget(null),
                        });
                }}
            />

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
                        aria-label={s.tambahAsuransi}
                        className="flex max-h-[calc(100vh-2rem)] w-full max-w-2xl flex-col overflow-hidden rounded-xl bg-white shadow-2xl dark:bg-stone-900"
                    >
                        <div className="flex items-center justify-between gap-3 border-b border-stone-100 px-5 py-4 dark:border-stone-800">
                            <h2 className="font-semibold">{s.tambahAsuransi}</h2>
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
                            action={ENDPOINT}
                            method="post"
                            className="flex min-h-0 flex-col"
                            onSuccess={() => setTambahTerbuka(false)}
                        >
                            {({ errors, processing }) => (
                                <>
                                    <div className="grid gap-4 overflow-y-auto px-5 py-4 sm:grid-cols-2">
                                        <Isian banks={banks} errors={errors} />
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
        </AppLayout>
    );
}
