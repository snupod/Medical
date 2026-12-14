import { useForm, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { GalatApi, kirimJson } from '../../../../api';
import { kamus } from '../../../../bahasa';
import { btnPrimary, btnSecondary, Field, Flash, inputCls } from '../../../../components/Controls';
import AppLayout from '../../../../layouts/AppLayout';
import type { SharedProps } from '../../../../types';

interface OpsiNama {
    id: number;
    nama: string;
}

interface BarangPilihan {
    id: number;
    kode: string | null;
    nama: string;
}

interface Props {
    title: string;
    suppliers: OpsiNama[];
    barangs: BarangPilihan[];
    satuan: unknown[];
    batch: { obat: unknown[]; inventaris: unknown[] };
}

interface ItemReturForm {
    kode: string;
    nama: string;
    batch: string;
    qty: string;
}

interface ItemBarangForm {
    barang_id: string;
    qty: string;
}

export default function PengeluaranBarang(props: Props) {
    const { tampilan } = usePage<SharedProps>().props;
    const s = kamus[tampilan.bahasa];

    const form = useForm({
        jenis_pengeluaran: 'tidak_terduga',
        supplier_id: '',
        keterangan: '',
        tanggal_return: '',
        kode_barang_keluar: '',
        nama_pemeriksa: '',
        nama_approver: '',
        pembelian_id: '',
    });
    const [returItems, setReturItems] = useState<ItemReturForm[]>([{ kode: '', nama: '', batch: '', qty: '1' }]);
    const [barangItems, setBarangItems] = useState<ItemBarangForm[]>([{ barang_id: '', qty: '1' }]);
    const [galatKode, setGalatKode] = useState('');

    const isRetur = form.data.jenis_pengeluaran.startsWith('return');

    const generateKode = async () => {
        setGalatKode('');
        try {
            const balasan = await kirimJson<{ kode?: string }>('/api/pengeluaran-barang/generate-kode', {
                jenis_pengeluaran: form.data.jenis_pengeluaran,
            });
            if (balasan.kode) form.setData('kode_barang_keluar', balasan.kode);
        } catch (e) {
            setGalatKode(e instanceof GalatApi ? e.message : s.galatMuat);
        }
    };

    const kirim = () => {
        form.transform((data) => ({
            ...data,
            supplier_id: data.supplier_id === '' ? undefined : data.supplier_id,
            pembelian_id: data.pembelian_id === '' ? undefined : data.pembelian_id,
            retur_items: isRetur
                ? returItems
                      .filter((it) => it.kode.trim() || it.nama.trim())
                      .map((it) => ({
                          kode: it.kode,
                          nama: it.nama,
                          batch: it.batch || undefined,
                          qty: Number(it.qty) || undefined,
                      }))
                : undefined,
            barang_items: !isRetur
                ? barangItems
                      .filter((it) => it.barang_id !== '')
                      .map((it) => ({
                          barang_id: String(it.barang_id),
                          qty: Number(it.qty) || undefined,
                      }))
                : undefined,
        }));
        form.post('/gudang/pengeluaran-barang', { preserveScroll: true });
    };

    return (
        <AppLayout>
            <Flash />
            <h1 className="mt-2 text-2xl font-bold">{props.title}</h1>

            <section className="mt-4 rounded-lg border border-stone-200 bg-white p-5 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
                    <Field label={s.jenisPengeluaran} error={form.errors.jenis_pengeluaran}>
                        <select
                            value={form.data.jenis_pengeluaran}
                            onChange={(e) => form.setData('jenis_pengeluaran', e.target.value)}
                            className={inputCls}
                        >
                            <option value="return">{s.jenisPengeluaranRetur}</option>
                            <option value="return_utama">{s.jenisPengeluaranReturUtama}</option>
                            <option value="tidak_terduga">{s.jenisPengeluaranTidakTerduga}</option>
                            <option value="tidak_terduga_utama">{s.jenisPengeluaranTidakTerdugaUtama}</option>
                        </select>
                    </Field>
                    <Field label={s.supplier} error={form.errors.supplier_id}>
                        <select
                            value={form.data.supplier_id}
                            onChange={(e) => form.setData('supplier_id', e.target.value)}
                            className={inputCls}
                        >
                            <option value="">—</option>
                            {props.suppliers.map((sp) => (
                                <option key={sp.id} value={sp.id}>
                                    {sp.nama}
                                </option>
                            ))}
                        </select>
                    </Field>
                    <div>
                        <Field label={s.kodeBarangKeluar} error={form.errors.kode_barang_keluar}>
                            <input
                                value={form.data.kode_barang_keluar}
                                onChange={(e) => form.setData('kode_barang_keluar', e.target.value)}
                                className={inputCls}
                            />
                        </Field>
                        <button
                            type="button"
                            className={`${btnSecondary} mt-1.5 w-full justify-center`}
                            onClick={() => void generateKode()}
                        >
                            <i className="fa-solid fa-wand-magic-sparkles" aria-hidden="true" />
                            {s.generateKode}
                        </button>
                        {galatKode ? <p className="mt-1 text-xs text-red-600">{galatKode}</p> : null}
                    </div>
                    <Field label={s.tanggalReturn} error={form.errors.tanggal_return}>
                        <input
                            type="date"
                            value={form.data.tanggal_return}
                            onChange={(e) => form.setData('tanggal_return', e.target.value)}
                            className={inputCls}
                        />
                    </Field>
                    <Field label={s.namaPemeriksa} error={form.errors.nama_pemeriksa}>
                        <input
                            value={form.data.nama_pemeriksa}
                            onChange={(e) => form.setData('nama_pemeriksa', e.target.value)}
                            className={inputCls}
                        />
                    </Field>
                    <Field label={s.namaApprover} error={form.errors.nama_approver}>
                        <input
                            value={form.data.nama_approver}
                            onChange={(e) => form.setData('nama_approver', e.target.value)}
                            className={inputCls}
                        />
                    </Field>
                    <div className="sm:col-span-2">
                        <Field label={s.keterangan} error={form.errors.keterangan}>
                            <input
                                value={form.data.keterangan}
                                onChange={(e) => form.setData('keterangan', e.target.value)}
                                className={inputCls}
                            />
                        </Field>
                    </div>
                </div>

                {isRetur ? (
                    <div className="mt-5 space-y-2">
                        <p className="text-sm font-semibold">{s.returSupplier}</p>
                        {returItems.map((it, i) => (
                            <div key={i} className="grid grid-cols-[1fr_1fr_1fr_5rem_auto] items-end gap-2">
                                <Field label={i === 0 ? 'Kode' : ''}>
                                    <input
                                        value={it.kode}
                                        onChange={(e) =>
                                            setReturItems((lama) =>
                                                lama.map((x, j) => (j === i ? { ...x, kode: e.target.value } : x)),
                                            )
                                        }
                                        className={inputCls}
                                    />
                                </Field>
                                <Field label={i === 0 ? s.nama : ''}>
                                    <input
                                        value={it.nama}
                                        onChange={(e) =>
                                            setReturItems((lama) =>
                                                lama.map((x, j) => (j === i ? { ...x, nama: e.target.value } : x)),
                                            )
                                        }
                                        className={inputCls}
                                    />
                                </Field>
                                <Field label={i === 0 ? 'Batch' : ''}>
                                    <input
                                        value={it.batch}
                                        onChange={(e) =>
                                            setReturItems((lama) =>
                                                lama.map((x, j) => (j === i ? { ...x, batch: e.target.value } : x)),
                                            )
                                        }
                                        className={inputCls}
                                    />
                                </Field>
                                <Field label={i === 0 ? 'Qty' : ''}>
                                    <input
                                        type="number"
                                        min={1}
                                        value={it.qty}
                                        onChange={(e) =>
                                            setReturItems((lama) =>
                                                lama.map((x, j) => (j === i ? { ...x, qty: e.target.value } : x)),
                                            )
                                        }
                                        className={inputCls}
                                    />
                                </Field>
                                <button
                                    type="button"
                                    aria-label={s.hapus}
                                    title={s.hapus}
                                    disabled={returItems.length <= 1}
                                    className="mb-0.5 inline-flex size-9 cursor-pointer items-center justify-center rounded-md border border-red-200 bg-red-50 text-red-700 transition-colors hover:bg-red-100 disabled:opacity-40 dark:border-red-900/60 dark:bg-red-950/40 dark:text-red-300"
                                    onClick={() => setReturItems((lama) => lama.filter((_, j) => j !== i))}
                                >
                                    <i className="fa-solid fa-trash" aria-hidden="true" />
                                </button>
                            </div>
                        ))}
                        <button
                            type="button"
                            className={btnSecondary}
                            onClick={() =>
                                setReturItems((lama) => [...lama, { kode: '', nama: '', batch: '', qty: '1' }])
                            }
                        >
                            <i className="fa-solid fa-plus" aria-hidden="true" />
                            {s.tambahItem}
                        </button>
                    </div>
                ) : (
                    <div className="mt-5 space-y-2">
                        <p className="text-sm font-semibold">{s.barang}</p>
                        {barangItems.map((it, i) => (
                            <div key={i} className="grid grid-cols-[2fr_6rem_auto] items-end gap-2">
                                <Field label={i === 0 ? s.barang : ''}>
                                    <select
                                        value={it.barang_id}
                                        onChange={(e) =>
                                            setBarangItems((lama) =>
                                                lama.map((x, j) => (j === i ? { ...x, barang_id: e.target.value } : x)),
                                            )
                                        }
                                        className={inputCls}
                                    >
                                        <option value="">—</option>
                                        {props.barangs.map((b) => (
                                            <option key={b.id} value={b.id}>
                                                {b.kode ?? b.nama} · {b.nama}
                                            </option>
                                        ))}
                                    </select>
                                </Field>
                                <Field label={i === 0 ? 'Qty' : ''}>
                                    <input
                                        type="number"
                                        min={1}
                                        value={it.qty}
                                        onChange={(e) =>
                                            setBarangItems((lama) =>
                                                lama.map((x, j) => (j === i ? { ...x, qty: e.target.value } : x)),
                                            )
                                        }
                                        className={inputCls}
                                    />
                                </Field>
                                <button
                                    type="button"
                                    aria-label={s.hapus}
                                    title={s.hapus}
                                    disabled={barangItems.length <= 1}
                                    className="mb-0.5 inline-flex size-9 cursor-pointer items-center justify-center rounded-md border border-red-200 bg-red-50 text-red-700 transition-colors hover:bg-red-100 disabled:opacity-40 dark:border-red-900/60 dark:bg-red-950/40 dark:text-red-300"
                                    onClick={() => setBarangItems((lama) => lama.filter((_, j) => j !== i))}
                                >
                                    <i className="fa-solid fa-trash" aria-hidden="true" />
                                </button>
                            </div>
                        ))}
                        <button
                            type="button"
                            className={btnSecondary}
                            onClick={() => setBarangItems((lama) => [...lama, { barang_id: '', qty: '1' }])}
                        >
                            <i className="fa-solid fa-plus" aria-hidden="true" />
                            {s.tambahItem}
                        </button>
                    </div>
                )}

                <div className="mt-5 flex justify-end">
                    <button type="button" className={btnPrimary} disabled={form.processing} onClick={kirim}>
                        {form.processing ? s.menyimpan : s.simpan}
                    </button>
                </div>
            </section>
        </AppLayout>
    );
}
