import { router, useForm, usePage } from '@inertiajs/react';
import { useEffect, useState } from 'react';

import { aliranPermintaan } from '../../../../api';
import { kamus } from '../../../../bahasa';
import { btnPrimary, btnSecondary, Field, Flash, inputCls } from '../../../../components/Controls';
import AppLayout from '../../../../layouts/AppLayout';
import type { SharedProps } from '../../../../types';

interface DaftarBarang {
    id: number;
    kode: string | null;
    nama: string;
    jenis_barang: string | null;
}

interface RingkasPermintaan {
    kode_request: string;
    tanggal_input: string;
    nama_klinik: string;
    kode_klinik: string;
    status: string;
}

interface RingkasKirim {
    kode_request: string;
    tanggal_request: string;
    nama_klinik: string;
}

interface WebSettingRingkas {
    kode_klinik?: string | null;
    nama?: string | null;
}

interface Props {
    title: string;
    dabar: DaftarBarang[];
    request: RingkasPermintaan[];
    data_kirim: RingkasKirim[];
    webSetting: WebSettingRingkas | null;
    isMaster: boolean;
}

interface ItemForm {
    kode_barang: string;
    nama_barang: string;
    jumlah: string;
    jenis_barang: string;
}

export default function PermintaanBarang(props: Props) {
    const { tampilan } = usePage<SharedProps>().props;
    const s = kamus[tampilan.bahasa];

    // Muat ulang daftar saat permintaan berubah dari gudang utama atau klinik lain.
    useEffect(() => {
        const tutup = aliranPermintaan(() => router.reload());
        return tutup;
    }, []);

    const form = useForm({
        kode_request: '',
        kode_klinik: props.webSetting?.kode_klinik ?? '',
        nama_klinik: props.webSetting?.nama ?? '',
        status: '0',
    });
    const [items, setItems] = useState<ItemForm[]>([
        { kode_barang: '', nama_barang: '', jumlah: '1', jenis_barang: '' },
    ]);

    const ubahItem = (i: number, kunci: keyof ItemForm, v: string) =>
        setItems((lama) => lama.map((it, j) => (j === i ? { ...it, [kunci]: v } : it)));

    const pilihBarang = (i: number, id: string) => {
        const d = props.dabar.find((x) => String(x.id) === id);
        setItems((lama) =>
            lama.map((it, j) =>
                j === i
                    ? {
                          ...it,
                          kode_barang: d?.kode ?? d?.nama ?? '',
                          nama_barang: d?.nama ?? '',
                          jenis_barang: d?.jenis_barang ?? '',
                      }
                    : it,
            ),
        );
    };

    const kirim = () => {
        form.transform((data) => ({
            ...data,
            items: items
                .filter((it) => it.nama_barang.trim())
                .map((it) => ({
                    kode_barang: it.kode_barang,
                    nama_barang: it.nama_barang,
                    jumlah: Number(it.jumlah) || 0,
                    jenis_barang: it.jenis_barang || 'obat',
                })),
        }));
        form.post('/gudang/permintaan-barang', {
            preserveScroll: true,
            onSuccess: () => {
                form.reset('kode_request');
                setItems([{ kode_barang: '', nama_barang: '', jumlah: '1', jenis_barang: '' }]);
            },
        });
    };

    return (
        <AppLayout>
            <Flash />
            <h1 className="mt-2 text-2xl font-bold">{props.title}</h1>

            <section className="mt-4 rounded-lg border border-stone-200 bg-white p-5 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <h2 className="flex items-center gap-2 font-semibold">
                    <i className="fa-solid fa-file-circle-plus text-teal-600" aria-hidden="true" />
                    {s.buatPermintaan}
                </h2>
                <div className="mt-4 grid gap-4 sm:grid-cols-3">
                    <Field label={s.kodeRequest} error={form.errors.kode_request}>
                        <input
                            value={form.data.kode_request}
                            onChange={(e) => form.setData('kode_request', e.target.value)}
                            className={inputCls}
                        />
                    </Field>
                    <Field label={s.kodeKlinik} error={form.errors.kode_klinik}>
                        <input
                            value={form.data.kode_klinik}
                            onChange={(e) => form.setData('kode_klinik', e.target.value)}
                            className={inputCls}
                        />
                    </Field>
                    <Field label={s.namaKlinik} error={form.errors.nama_klinik}>
                        <input
                            value={form.data.nama_klinik}
                            onChange={(e) => form.setData('nama_klinik', e.target.value)}
                            className={inputCls}
                        />
                    </Field>
                </div>

                <div className="mt-5 space-y-2">
                    {items.map((it, i) => (
                        <div key={i} className="grid grid-cols-[2fr_1fr_auto] items-end gap-2">
                            <Field label={i === 0 ? s.barang : ''}>
                                <select
                                    value={props.dabar.find((d) => (d.kode ?? d.nama) === it.kode_barang)?.id ?? ''}
                                    onChange={(e) => pilihBarang(i, e.target.value)}
                                    className={inputCls}
                                >
                                    <option value="">—</option>
                                    {props.dabar.map((d) => (
                                        <option key={d.id} value={d.id}>
                                            {d.kode ?? d.nama} · {d.nama}
                                        </option>
                                    ))}
                                </select>
                            </Field>
                            <Field label={i === 0 ? s.jumlah : ''}>
                                <input
                                    type="number"
                                    min={1}
                                    value={it.jumlah}
                                    onChange={(e) => ubahItem(i, 'jumlah', e.target.value)}
                                    className={inputCls}
                                />
                            </Field>
                            <button
                                type="button"
                                aria-label={s.hapus}
                                title={s.hapus}
                                disabled={items.length <= 1}
                                className="mb-0.5 inline-flex size-9 cursor-pointer items-center justify-center rounded-md border border-red-200 bg-red-50 text-red-700 transition-colors hover:bg-red-100 disabled:opacity-40 dark:border-red-900/60 dark:bg-red-950/40 dark:text-red-300"
                                onClick={() => setItems((lama) => lama.filter((_, j) => j !== i))}
                            >
                                <i className="fa-solid fa-trash" aria-hidden="true" />
                            </button>
                        </div>
                    ))}
                </div>

                <div className="mt-4 flex flex-wrap items-center justify-between gap-2">
                    <button
                        type="button"
                        className={btnSecondary}
                        onClick={() =>
                            setItems((lama) => [
                                ...lama,
                                { kode_barang: '', nama_barang: '', jumlah: '1', jenis_barang: '' },
                            ])
                        }
                    >
                        <i className="fa-solid fa-plus" aria-hidden="true" />
                        {s.tambahItem}
                    </button>
                    <button type="button" className={btnPrimary} disabled={form.processing} onClick={kirim}>
                        {form.processing ? s.menyimpan : s.simpan}
                    </button>
                </div>
            </section>

            <div className="mt-4 grid items-start gap-4 lg:grid-cols-2">
                <section className="overflow-x-auto rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
                    <div className="border-b border-stone-100 px-4 py-3 dark:border-stone-800">
                        <h2 className="text-sm font-semibold">{s.permintaan}</h2>
                    </div>
                    <table className="w-full text-left text-sm">
                        <thead className="border-b border-stone-200 bg-stone-50 dark:border-stone-800 dark:bg-stone-800">
                            <tr>
                                <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                    {s.kodeRequest}
                                </th>
                                <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                    {s.tanggalInput}
                                </th>
                                <th className="px-4 py-3 text-center text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                    {s.status}
                                </th>
                            </tr>
                        </thead>
                        <tbody>
                            {props.request.map((r) => (
                                <tr
                                    key={r.kode_request}
                                    className="border-b border-stone-100 last:border-0 dark:border-stone-800"
                                >
                                    <td className="px-4 py-3 font-mono text-xs">{r.kode_request}</td>
                                    <td className="px-4 py-3 whitespace-nowrap">{r.tanggal_input}</td>
                                    <td className="px-4 py-3 text-center">{r.status}</td>
                                </tr>
                            ))}
                            {props.request.length === 0 ? (
                                <tr>
                                    <td colSpan={3} className="px-4 py-8 text-center text-stone-500">
                                        {s.kosong}
                                    </td>
                                </tr>
                            ) : null}
                        </tbody>
                    </table>
                </section>

                <section className="overflow-x-auto rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
                    <div className="border-b border-stone-100 px-4 py-3 dark:border-stone-800">
                        <h2 className="text-sm font-semibold">{s.dataBarangKeluar}</h2>
                    </div>
                    <table className="w-full text-left text-sm">
                        <thead className="border-b border-stone-200 bg-stone-50 dark:border-stone-800 dark:bg-stone-800">
                            <tr>
                                <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                    {s.kodeRequest}
                                </th>
                                <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                    {s.tanggal}
                                </th>
                                <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                    {s.namaKlinik}
                                </th>
                                <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400" />
                            </tr>
                        </thead>
                        <tbody>
                            {props.data_kirim.map((k, i) => (
                                <tr
                                    key={`${k.kode_request}-${i}`}
                                    className="border-b border-stone-100 last:border-0 dark:border-stone-800"
                                >
                                    <td className="px-4 py-3 font-mono text-xs">{k.kode_request}</td>
                                    <td className="px-4 py-3 whitespace-nowrap">{k.tanggal_request}</td>
                                    <td className="px-4 py-3 whitespace-nowrap">{k.nama_klinik}</td>
                                    <td className="px-4 py-3 whitespace-nowrap">
                                        <a
                                            href={`/gudang/permintaan-barang/${encodeURIComponent(k.kode_request)}/cetak`}
                                            target="_blank"
                                            rel="noreferrer"
                                            className={btnSecondary}
                                        >
                                            Cetak
                                        </a>
                                    </td>
                                </tr>
                            ))}
                            {props.data_kirim.length === 0 ? (
                                <tr>
                                    <td colSpan={4} className="px-4 py-8 text-center text-stone-500">
                                        {s.kosong}
                                    </td>
                                </tr>
                            ) : null}
                        </tbody>
                    </table>
                </section>
            </div>
        </AppLayout>
    );
}
