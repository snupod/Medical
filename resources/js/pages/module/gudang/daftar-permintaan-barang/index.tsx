import { router, usePage } from '@inertiajs/react';
import { useEffect, useState } from 'react';

import { aliranPermintaan, GalatApi, kirimJson } from '../../../../api';
import { kamus } from '../../../../bahasa';
import { btnPrimary, btnSecondary, Field, Flash, inputCls, ToastLokal } from '../../../../components/Controls';
import AppLayout from '../../../../layouts/AppLayout';
import type { SharedProps } from '../../../../types';

interface RingkasPermintaan {
    kode_request: string;
    tanggal_input: string;
    nama_klinik: string;
    kode_klinik: string;
    status: string;
}

interface Props {
    title: string;
    permintaan: RingkasPermintaan[];
    dabar: unknown[];
    isMaster: boolean;
    webSetting: unknown;
}

export default function DaftarPermintaan(props: Props) {
    const { tampilan } = usePage<SharedProps>().props;
    const s = kamus[tampilan.bahasa];

    // Muat ulang daftar saat permintaan berubah dari klinik mana pun.
    useEffect(() => {
        const tutup = aliranPermintaan(() => router.reload());
        return tutup;
    }, []);

    const [kode, setKode] = useState('');
    const [tanggal, setTanggal] = useState(() => {
        const d = new Date();
        return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`;
    });
    const [mengirim, setMengirim] = useState(false);
    const [galat, setGalat] = useState('');
    const [toast, setToast] = useState<{ pesan: string; kunci: number } | null>(null);

    const konfirmasi = async () => {
        setGalat('');
        if (!kode) {
            setGalat(s.lengkapiField);
            return;
        }
        setMengirim(true);
        try {
            const balasan = await kirimJson<{ success: boolean; message?: string }>(
                '/gudang/daftar-permintaan-barang/konfirmasi',
                { detail_kode_request: kode, detail_tanggal: tanggal },
            );
            if (balasan.success === false) {
                setGalat(balasan.message ?? s.galatMuat);
                return;
            }
            setToast({ pesan: balasan.message ?? s.tersimpan, kunci: Date.now() });
            router.reload();
        } catch (e) {
            setGalat(e instanceof GalatApi ? e.message : s.galatMuat);
        } finally {
            setMengirim(false);
        }
    };

    return (
        <AppLayout>
            <Flash />
            {toast ? (
                <ToastLokal
                    pesan={toast.pesan}
                    jenis="sukses"
                    kunci={toast.kunci}
                    labelTutup={s.tutup}
                    onTutup={() => setToast(null)}
                />
            ) : null}

            <h1 className="mt-2 text-2xl font-bold">{props.title}</h1>

            <section className="mt-4 rounded-lg border border-stone-200 bg-white p-5 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <h2 className="flex items-center gap-2 font-semibold">
                    <i className="fa-solid fa-circle-check text-teal-600" aria-hidden="true" />
                    {s.konfirmasiPermintaan}
                </h2>
                <div className="mt-4 grid gap-4 sm:grid-cols-3">
                    <Field label={s.kodeRequest}>
                        <select value={kode} onChange={(e) => setKode(e.target.value)} className={inputCls}>
                            <option value="">—</option>
                            {props.permintaan.map((p) => (
                                <option key={p.kode_request} value={p.kode_request}>
                                    {p.kode_request} · {p.nama_klinik}
                                </option>
                            ))}
                        </select>
                    </Field>
                    <Field label={s.tanggal}>
                        <input
                            type="date"
                            value={tanggal}
                            onChange={(e) => setTanggal(e.target.value)}
                            className={inputCls}
                        />
                    </Field>
                    <div className="flex items-end">
                        <button
                            type="button"
                            className={btnPrimary}
                            disabled={mengirim}
                            onClick={() => void konfirmasi()}
                        >
                            {mengirim ? s.menyimpan : s.konfirmasiPermintaan}
                        </button>
                    </div>
                </div>
                {galat ? (
                    <p className="mt-4 flex items-center gap-2 rounded-md bg-red-50 px-3 py-2 text-xs font-medium text-red-700 dark:bg-red-950/40 dark:text-red-300">
                        <i className="fa-solid fa-triangle-exclamation" aria-hidden="true" />
                        {galat}
                    </p>
                ) : null}
            </section>

            <section className="mt-4 overflow-x-auto rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <table className="w-full text-left text-sm">
                    <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                        <tr>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.kodeRequest}
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.tanggalInput}
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.namaKlinik}
                            </th>
                            <th className="px-4 py-3 text-center text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.status}
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400" />
                        </tr>
                    </thead>
                    <tbody className="[&>tr:nth-child(even)]:bg-stone-50/60 dark:[&>tr:nth-child(even)]:bg-stone-800/40">
                        {props.permintaan.map((p) => (
                            <tr
                                key={p.kode_request}
                                className="border-b border-stone-100 last:border-0 dark:border-stone-800"
                            >
                                <td className="px-4 py-3 font-mono text-xs">{p.kode_request}</td>
                                <td className="px-4 py-3 whitespace-nowrap">{p.tanggal_input}</td>
                                <td className="px-4 py-3 whitespace-nowrap">{p.nama_klinik}</td>
                                <td className="px-4 py-3 text-center">{p.status}</td>
                                <td className="px-4 py-3 whitespace-nowrap">
                                    <a
                                        href={`/gudang/permintaan-barang/${encodeURIComponent(p.kode_request)}/cetak`}
                                        target="_blank"
                                        rel="noreferrer"
                                        className={btnSecondary}
                                    >
                                        Cetak
                                    </a>
                                </td>
                            </tr>
                        ))}
                        {props.permintaan.length === 0 ? (
                            <tr>
                                <td colSpan={5} className="px-4 py-10 text-center text-stone-500">
                                    {s.kosong}
                                </td>
                            </tr>
                        ) : null}
                    </tbody>
                </table>
            </section>
        </AppLayout>
    );
}
