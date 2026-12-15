import { usePage } from '@inertiajs/react';
import { useState } from 'react';

import { GalatApi, kirimJson } from '../../../api';
import { kamus } from '../../../bahasa';
import { btnPrimary, btnSecondary, Field, Flash, inputCls, ToastLokal } from '../../../components/Controls';
import AppLayout from '../../../layouts/AppLayout';
import type { SharedProps } from '../../../types';

interface SupplierPilihan {
    id: number;
    nama: string;
}

interface Props {
    title: string;
    suppliers: SupplierPilihan[];
}

interface ItemForm {
    nama_obat_alkes: string;
    kode_obat_alkes: string;
    qty: string;
    harga_satuan: string;
    diskon: string;
    exp: string;
    batch: string;
    sub_total: string;
    lokasi: string;
    deskripsi_barang: string;
}

const itemKosong = (): ItemForm => ({
    nama_obat_alkes: '',
    kode_obat_alkes: '',
    qty: '1',
    harga_satuan: '0',
    diskon: '',
    exp: '',
    batch: '',
    sub_total: '0',
    lokasi: '',
    deskripsi_barang: '',
});

export default function Pembelian(props: Props) {
    const { tampilan } = usePage<SharedProps>().props;
    const s = kamus[tampilan.bahasa];

    const [jenis, setJenis] = useState('obat');
    const [nomorFaktur, setNomorFaktur] = useState('');
    const [supplier, setSupplier] = useState('');
    const [noPoSp, setNoPoSp] = useState('');
    const [noSuratJalan, setNoSuratJalan] = useState('');
    const [noFakturSupplier, setNoFakturSupplier] = useState('');
    const [tanggalTerima, setTanggalTerima] = useState('');
    const [tanggalFaktur, setTanggalFaktur] = useState('');
    const [tanggalJatuhTempo, setTanggalJatuhTempo] = useState('');
    const [pajakPpn, setPajakPpn] = useState('');
    const [metodeHna, setMetodeHna] = useState('');
    const [diskonHeader, setDiskonHeader] = useState('');
    const [materai, setMaterai] = useState('');
    const [koreksi, setKoreksi] = useState('');
    const [penerima, setPenerima] = useState('');
    const [tglPembelian, setTglPembelian] = useState('');
    const [items, setItems] = useState<ItemForm[]>([itemKosong()]);
    const [mengirim, setMengirim] = useState(false);
    const [tersimpan, setTersimpan] = useState('');
    const [galat, setGalat] = useState('');
    const [toast, setToast] = useState<{ pesan: string; kunci: number } | null>(null);

    const ubahItem = (i: number, kunci: keyof ItemForm, v: string) =>
        setItems((lama) =>
            lama.map((it, j) => {
                if (j !== i) return it;
                const baru = { ...it, [kunci]: v };
                if (kunci === 'qty' || kunci === 'harga_satuan') {
                    baru.sub_total = String((Number(baru.qty) || 0) * (Number(baru.harga_satuan) || 0));
                }
                return baru;
            }),
        );

    const subTotal = items.reduce((acc, it) => acc + (Number(it.sub_total) || 0), 0);
    const total = subTotal + (Number(pajakPpn) || 0) - (Number(diskonHeader) || 0);

    const generateFaktur = async () => {
        setGalat('');
        try {
            const balasan = await kirimJson<{ nomor_faktur?: string }>('/api/pembelian/generate-faktur', {
                jenis_pembelian: jenis,
            });
            if (balasan.nomor_faktur) setNomorFaktur(balasan.nomor_faktur);
        } catch (e) {
            setGalat(e instanceof GalatApi ? e.message : s.galatMuat);
        }
    };

    const simpan = async () => {
        setGalat('');
        if (!nomorFaktur.trim() || !penerima.trim()) {
            setGalat(s.lengkapiField);
            return;
        }
        setMengirim(true);
        try {
            const balasan = await kirimJson<{ message?: string }>('/pembelian/add', {
                jenis_pembelian: jenis,
                nomor_faktur: nomorFaktur,
                supplier: supplier || undefined,
                no_po_sp: noPoSp || undefined,
                no_surat_jalan: noSuratJalan || undefined,
                no_faktur_supplier: noFakturSupplier || undefined,
                tanggal_terima_barang: tanggalTerima || undefined,
                tanggal_faktur: tanggalFaktur || undefined,
                tanggal_jatuh_tempo: tanggalJatuhTempo || undefined,
                pajak_ppn: pajakPpn || undefined,
                metode_hna: metodeHna || undefined,
                diskon_header: diskonHeader || undefined,
                sub_total: String(subTotal),
                total_diskon: diskonHeader || undefined,
                ppn_total: pajakPpn || undefined,
                total: String(total),
                materai: materai || undefined,
                koreksi: koreksi || undefined,
                penerima_barang: penerima,
                tgl_pembelian: tglPembelian || undefined,
                details: items
                    .filter((it) => it.nama_obat_alkes.trim())
                    .map((it) => ({
                        nama_obat_alkes: it.nama_obat_alkes,
                        kode_obat_alkes: it.kode_obat_alkes,
                        qty: it.qty,
                        harga_satuan: it.harga_satuan,
                        diskon: it.diskon || undefined,
                        exp: it.exp || undefined,
                        batch: it.batch || undefined,
                        sub_total: it.sub_total,
                        lokasi: it.lokasi || undefined,
                        deskripsi_barang: it.deskripsi_barang || undefined,
                    })),
            });
            setToast({ pesan: balasan.message ?? s.tersimpan, kunci: Date.now() });
            setTersimpan(nomorFaktur);
            setNomorFaktur('');
            setItems([itemKosong()]);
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

            {tersimpan ? (
                <p className="mt-3">
                    <a
                        href={`/pembelian/${encodeURIComponent(tersimpan)}/cetak`}
                        target="_blank"
                        rel="noreferrer"
                        className={btnSecondary}
                    >
                        Cetak Faktur {tersimpan}
                    </a>
                </p>
            ) : null}

            <h1 className="mt-2 text-2xl font-bold">{props.title}</h1>

            <section className="mt-4 rounded-lg border border-stone-200 bg-white p-5 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
                    <Field label={s.jenisPembelian}>
                        <select value={jenis} onChange={(e) => setJenis(e.target.value)} className={inputCls}>
                            <option value="obat">Obat</option>
                            <option value="obat_klinik">Obat Klinik</option>
                            <option value="inventaris">Inventaris</option>
                            <option value="inventaris_klinik">Inventaris Klinik</option>
                        </select>
                    </Field>
                    <div>
                        <Field label={s.nomorFaktur}>
                            <input
                                value={nomorFaktur}
                                onChange={(e) => setNomorFaktur(e.target.value)}
                                className={inputCls}
                            />
                        </Field>
                        <button
                            type="button"
                            className={`${btnSecondary} mt-1.5 w-full justify-center`}
                            onClick={() => void generateFaktur()}
                        >
                            <i className="fa-solid fa-wand-magic-sparkles" aria-hidden="true" />
                            {s.generateKode}
                        </button>
                    </div>
                    <Field label={s.supplier}>
                        <select value={supplier} onChange={(e) => setSupplier(e.target.value)} className={inputCls}>
                            <option value="">—</option>
                            {props.suppliers.map((sp) => (
                                <option key={sp.id} value={sp.nama}>
                                    {sp.nama}
                                </option>
                            ))}
                        </select>
                    </Field>
                    <Field label={s.penerimaBarang}>
                        <input value={penerima} onChange={(e) => setPenerima(e.target.value)} className={inputCls} />
                    </Field>
                    <Field label="No. PO/SP">
                        <input value={noPoSp} onChange={(e) => setNoPoSp(e.target.value)} className={inputCls} />
                    </Field>
                    <Field label="No. Surat Jalan">
                        <input
                            value={noSuratJalan}
                            onChange={(e) => setNoSuratJalan(e.target.value)}
                            className={inputCls}
                        />
                    </Field>
                    <Field label="No. Faktur Supplier">
                        <input
                            value={noFakturSupplier}
                            onChange={(e) => setNoFakturSupplier(e.target.value)}
                            className={inputCls}
                        />
                    </Field>
                    <Field label={s.tanggalTerima}>
                        <input
                            type="date"
                            value={tanggalTerima}
                            onChange={(e) => setTanggalTerima(e.target.value)}
                            className={inputCls}
                        />
                    </Field>
                    <Field label={s.tanggalFaktur}>
                        <input
                            type="date"
                            value={tanggalFaktur}
                            onChange={(e) => setTanggalFaktur(e.target.value)}
                            className={inputCls}
                        />
                    </Field>
                    <Field label={s.tanggalJatuhTempo}>
                        <input
                            type="date"
                            value={tanggalJatuhTempo}
                            onChange={(e) => setTanggalJatuhTempo(e.target.value)}
                            className={inputCls}
                        />
                    </Field>
                    <Field label={s.tglPembelian}>
                        <input
                            type="date"
                            value={tglPembelian}
                            onChange={(e) => setTglPembelian(e.target.value)}
                            className={inputCls}
                        />
                    </Field>
                    <Field label={s.pajakPpn}>
                        <input value={pajakPpn} onChange={(e) => setPajakPpn(e.target.value)} className={inputCls} />
                    </Field>
                    <Field label={s.diskonHeader}>
                        <input
                            value={diskonHeader}
                            onChange={(e) => setDiskonHeader(e.target.value)}
                            className={inputCls}
                        />
                    </Field>
                    <Field label={s.metodeHna}>
                        <input value={metodeHna} onChange={(e) => setMetodeHna(e.target.value)} className={inputCls} />
                    </Field>
                    <Field label={s.materai}>
                        <input value={materai} onChange={(e) => setMaterai(e.target.value)} className={inputCls} />
                    </Field>
                    <Field label={s.koreksi}>
                        <input value={koreksi} onChange={(e) => setKoreksi(e.target.value)} className={inputCls} />
                    </Field>
                </div>

                <div className="mt-5 space-y-2">
                    <p className="text-sm font-semibold">{s.rincian}</p>
                    {items.map((it, i) => (
                        <div
                            key={i}
                            className="grid grid-cols-2 items-end gap-2 rounded-lg border border-stone-200 p-3 sm:grid-cols-6 dark:border-stone-800"
                        >
                            <Field label={i === 0 ? s.namaObatAlkes : ''}>
                                <input
                                    value={it.nama_obat_alkes}
                                    onChange={(e) => ubahItem(i, 'nama_obat_alkes', e.target.value)}
                                    className={inputCls}
                                />
                            </Field>
                            <Field label={i === 0 ? s.kodeObatAlkes : ''}>
                                <input
                                    value={it.kode_obat_alkes}
                                    onChange={(e) => ubahItem(i, 'kode_obat_alkes', e.target.value)}
                                    className={inputCls}
                                />
                            </Field>
                            <Field label={i === 0 ? 'Qty' : ''}>
                                <input
                                    type="number"
                                    min={0}
                                    value={it.qty}
                                    onChange={(e) => ubahItem(i, 'qty', e.target.value)}
                                    className={inputCls}
                                />
                            </Field>
                            <Field label={i === 0 ? s.hargaSatuan : ''}>
                                <input
                                    type="number"
                                    min={0}
                                    value={it.harga_satuan}
                                    onChange={(e) => ubahItem(i, 'harga_satuan', e.target.value)}
                                    className={inputCls}
                                />
                            </Field>
                            <Field label={i === 0 ? 'Subtotal' : ''}>
                                <input
                                    value={it.sub_total}
                                    onChange={(e) => ubahItem(i, 'sub_total', e.target.value)}
                                    className={inputCls}
                                />
                            </Field>
                            <div className="flex justify-end">
                                <button
                                    type="button"
                                    aria-label={s.hapus}
                                    title={s.hapus}
                                    disabled={items.length <= 1}
                                    className="inline-flex size-9 cursor-pointer items-center justify-center rounded-md border border-red-200 bg-red-50 text-red-700 transition-colors hover:bg-red-100 disabled:opacity-40 dark:border-red-900/60 dark:bg-red-950/40 dark:text-red-300"
                                    onClick={() => setItems((lama) => lama.filter((_, j) => j !== i))}
                                >
                                    <i className="fa-solid fa-trash" aria-hidden="true" />
                                </button>
                            </div>
                        </div>
                    ))}
                    <button
                        type="button"
                        className={btnSecondary}
                        onClick={() => setItems((lama) => [...lama, itemKosong()])}
                    >
                        <i className="fa-solid fa-plus" aria-hidden="true" />
                        {s.tambahItem}
                    </button>
                </div>

                <div className="mt-4 flex flex-wrap items-center justify-between gap-2 rounded-lg bg-stone-50 px-4 py-3 dark:bg-stone-800">
                    <p className="text-sm text-stone-600 dark:text-stone-300">
                        Subtotal: <span className="font-mono font-bold">{subTotal.toLocaleString()}</span>
                    </p>
                    <p className="text-sm font-semibold">
                        {s.totalPembelian}:{' '}
                        <span className="font-mono text-base font-bold text-teal-700 dark:text-teal-300">
                            {total.toLocaleString()}
                        </span>
                    </p>
                </div>

                {galat ? (
                    <p className="mt-4 flex items-center gap-2 rounded-md bg-red-50 px-3 py-2 text-xs font-medium text-red-700 dark:bg-red-950/40 dark:text-red-300">
                        <i className="fa-solid fa-triangle-exclamation" aria-hidden="true" />
                        {galat}
                    </p>
                ) : null}

                <div className="mt-5 flex justify-end">
                    <button type="button" className={btnPrimary} disabled={mengirim} onClick={() => void simpan()}>
                        {mengirim ? s.menyimpan : s.simpan}
                    </button>
                </div>
            </section>
        </AppLayout>
    );
}
