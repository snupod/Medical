import { Link, useForm, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { kamus } from '../../../../bahasa';
import { btnPrimary, btnSecondary, Field, Flash, inputCls } from '../../../../components/Controls';
import { Panel } from '../../../../components/Keuangan';
import AppLayout from '../../../../layouts/AppLayout';
import type { SharedProps } from '../../../../types';

interface DokterOpsi {
    id: number;
    nama: string;
}

interface ItemForm {
    kode_barang: string;
    nama_barang: string;
    qty: string;
    satuan: string;
    instruksi: string;
    signa: string;
}

interface PasienOpsi {
    id: number;
    nama: string;
    no_rm: string;
}

interface PendaftaranOpsi {
    id: number;
    nomor_register: string;
    nomor_rm: string;
    tanggal_kujungan: string;
    pasien_id: number | null;
}

interface Props {
    frekuensi_resep: unknown[];
    dokters: DokterOpsi[];
    pasiens: PasienOpsi[];
    pendaftarans: PendaftaranOpsi[];
}

const itemKosong = (): ItemForm => ({
    kode_barang: '',
    nama_barang: '',
    qty: '1',
    satuan: '',
    instruksi: '',
    signa: '',
});

export default function ResepCreate(props: Props) {
    const page = usePage<SharedProps>();
    const s = kamus[page.props.tampilan.bahasa];
    const [items, setItems] = useState<ItemForm[]>([itemKosong()]);

    const form = useForm({
        pendaftaran_id: '',
        pasien_id: '',
        dokter_id: '',
        tanggal: new Date().toISOString().slice(0, 10),
        formularium: '1',
        items: [] as never[],
    });

    const ubahItem = (i: number, kunci: keyof ItemForm, nilai: string) =>
        setItems((lama) => lama.map((b, j) => (j === i ? { ...b, [kunci]: nilai } : b)));

    const kirim = () => {
        form.transform((data) => ({
            ...data,
            pasien_id: Number(data.pasien_id),
            pendaftaran_id: data.pendaftaran_id ? Number(data.pendaftaran_id) : undefined,
            dokter_id: data.dokter_id ? Number(data.dokter_id) : undefined,
            formularium: Number(data.formularium),
            items: items.map((it) => ({
                kode_barang: it.kode_barang,
                nama_barang: it.nama_barang,
                qty: Number(it.qty),
                satuan: it.satuan || undefined,
                instruksi: it.instruksi || undefined,
                signa: it.signa || undefined,
            })),
        }));
        form.post('/apotek/resep');
    };

    return (
        <AppLayout>
            <Flash />
            <div className="flex flex-wrap items-end justify-between gap-3">
                <h1 className="mt-2 text-2xl font-bold">{s.buatResep}</h1>
                <Link href="/apotek/resep" className={btnSecondary}>
                    {s.kembali}
                </Link>
            </div>

            <div className="mt-4">
                <Panel judul={s.buatResep}>
                    <form
                        className="px-4 py-4"
                        onSubmit={(e) => {
                            e.preventDefault();
                            kirim();
                        }}
                    >
                        <div className="grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
                            <Field label={s.pendaftaran} error={form.errors.pendaftaran_id}>
                                <select
                                    value={form.data.pendaftaran_id}
                                    onChange={(e) => {
                                        const kunjungan = props.pendaftarans.find(
                                            (k) => String(k.id) === e.target.value,
                                        );
                                        form.setData((data) => ({
                                            ...data,
                                            pendaftaran_id: e.target.value,
                                            pasien_id: kunjungan?.pasien_id
                                                ? String(kunjungan.pasien_id)
                                                : data.pasien_id,
                                        }));
                                    }}
                                    className={inputCls}
                                >
                                    <option value="">{s.pilih}</option>
                                    {props.pendaftarans.map((k) => (
                                        <option key={k.id} value={k.id}>
                                            {k.nomor_register} · {k.nomor_rm} · {k.tanggal_kujungan}
                                        </option>
                                    ))}
                                </select>
                            </Field>
                            <Field label={s.pasien} error={form.errors.pasien_id}>
                                <select
                                    value={form.data.pasien_id}
                                    onChange={(e) => form.setData('pasien_id', e.target.value)}
                                    required
                                    className={inputCls}
                                >
                                    <option value="">{s.pilih}</option>
                                    {props.pasiens.map((p) => (
                                        <option key={p.id} value={p.id}>
                                            {p.nama} · {p.no_rm}
                                        </option>
                                    ))}
                                </select>
                            </Field>
                            <Field label={s.dokter} error={form.errors.dokter_id}>
                                <select
                                    value={form.data.dokter_id}
                                    onChange={(e) => form.setData('dokter_id', e.target.value)}
                                    className={inputCls}
                                >
                                    <option value="">{s.pilih}</option>
                                    {props.dokters.map((d) => (
                                        <option key={d.id} value={d.id}>
                                            {d.nama}
                                        </option>
                                    ))}
                                </select>
                            </Field>
                            <Field label={s.tanggal} error={form.errors.tanggal}>
                                <input
                                    type="date"
                                    value={form.data.tanggal}
                                    onChange={(e) => form.setData('tanggal', e.target.value)}
                                    required
                                    className={inputCls}
                                />
                            </Field>
                            <Field label={s.formularium} error={form.errors.formularium}>
                                <select
                                    value={form.data.formularium}
                                    onChange={(e) => form.setData('formularium', e.target.value)}
                                    className={inputCls}
                                >
                                    <option value="1">F1</option>
                                    <option value="2">F2</option>
                                    <option value="3">F3</option>
                                </select>
                            </Field>
                        </div>

                        <h3 className="mt-5 text-sm font-semibold">{s.itemResep}</h3>
                        <div className="mt-2 space-y-3">
                            {items.map((it, i) => (
                                <div
                                    key={i}
                                    className="grid items-end gap-2 rounded-md border border-stone-200 px-3 py-3 sm:grid-cols-[10rem_1fr_7rem_8rem_1fr_1fr_auto] dark:border-stone-700"
                                >
                                    <Field label={i === 0 ? s.kodeBarang : ''}>
                                        <input
                                            value={it.kode_barang}
                                            onChange={(e) => ubahItem(i, 'kode_barang', e.target.value)}
                                            required
                                            aria-label={s.kodeBarang}
                                            className={inputCls}
                                        />
                                    </Field>
                                    <Field label={i === 0 ? s.namaBarang : ''}>
                                        <input
                                            value={it.nama_barang}
                                            onChange={(e) => ubahItem(i, 'nama_barang', e.target.value)}
                                            required
                                            aria-label={s.namaBarang}
                                            className={inputCls}
                                        />
                                    </Field>
                                    <Field label={i === 0 ? s.qtyLabel : ''}>
                                        <input
                                            type="number"
                                            min={0}
                                            step="any"
                                            value={it.qty}
                                            onChange={(e) => ubahItem(i, 'qty', e.target.value)}
                                            required
                                            aria-label={s.qtyLabel}
                                            className={inputCls}
                                        />
                                    </Field>
                                    <Field label={i === 0 ? s.satuan : ''}>
                                        <input
                                            value={it.satuan}
                                            onChange={(e) => ubahItem(i, 'satuan', e.target.value)}
                                            aria-label={s.satuan}
                                            className={inputCls}
                                        />
                                    </Field>
                                    <Field label={i === 0 ? s.instruksi : ''}>
                                        <input
                                            value={it.instruksi}
                                            onChange={(e) => ubahItem(i, 'instruksi', e.target.value)}
                                            aria-label={s.instruksi}
                                            className={inputCls}
                                        />
                                    </Field>
                                    <Field label={i === 0 ? s.signa : ''}>
                                        <input
                                            value={it.signa}
                                            onChange={(e) => ubahItem(i, 'signa', e.target.value)}
                                            aria-label={s.signa}
                                            className={inputCls}
                                        />
                                    </Field>
                                    <button
                                        type="button"
                                        aria-label={s.hapus}
                                        className="pb-2 text-stone-400 hover:text-red-600"
                                        disabled={items.length === 1}
                                        onClick={() => setItems((lama) => lama.filter((_, j) => j !== i))}
                                    >
                                        <i className="fa-solid fa-trash" aria-hidden="true" />
                                    </button>
                                </div>
                            ))}
                        </div>
                        <button
                            type="button"
                            className={`${btnSecondary} mt-3`}
                            onClick={() => setItems((lama) => [...lama, itemKosong()])}
                        >
                            <i className="fa-solid fa-plus" aria-hidden="true" /> {s.tambahItem}
                        </button>

                        <div className="mt-5 flex justify-end border-t border-stone-100 pt-4 dark:border-stone-800">
                            <button type="submit" className={btnPrimary} disabled={form.processing}>
                                {form.processing ? s.menyimpan : s.simpan}
                            </button>
                        </div>
                    </form>
                </Panel>
            </div>
        </AppLayout>
    );
}
