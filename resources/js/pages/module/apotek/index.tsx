import { useForm, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { ambilJson, kirimJson } from '../../../api';
import { kamus } from '../../../bahasa';
import { btnPrimary, btnSecondary, Field, Flash, inputCls, ToastLokal } from '../../../components/Controls';
import { Panel, rupiah, thCls } from '../../../components/Keuangan';
import AppLayout from '../../../layouts/AppLayout';
import type { SharedProps } from '../../../types';

interface Opsi {
    id: number;
    nama: string;
}

interface BarisStok {
    id: number;
    kode_obat: string;
    nama_obat: string;
    qty: number;
    satuan: string;
    expired: string;
    user_input: string;
}

interface StokTerbuka {
    id: number;
    kode_obat: string;
    nama_obat: string;
    volume: number;
    satuan: string;
    ukuran: number;
    tanggal_kadaluarsa: string;
}

interface Props {
    title: string;
    dokter: Opsi[];
    poli: Opsi[];
    penjamin: Opsi[];
    stok: BarisStok[];
    stok_terbuka: StokTerbuka[];
    embalase: unknown;
    obat: unknown[];
    satuan: unknown[];
}

interface BarisObat {
    nama: string;
    kode: string;
    harga: string;
    qty: string;
}

const barisKosong = (): BarisObat => ({ nama: '', kode: '', harga: '', qty: '1' });

export default function Apotek(props: Props) {
    const page = usePage<SharedProps>();
    const s = kamus[page.props.tampilan.bahasa];
    const bolehBuat = page.props.auth.permissions.includes('apotek.resep_create');

    const [baris, setBaris] = useState<BarisObat[]>([barisKosong()]);
    const [embalase, setEmbalase] = useState(0);
    const [toast, setToast] = useState<{ pesan: string; jenis: 'sukses' | 'galat'; kunci: number } | null>(null);

    const form = useForm({
        no_rawat: '',
        no_rm: '',
        nama: '',
        alamat: '',
        resep: '',
        faktur_apotek: '',
        dokter: '',
        dokter_id: '',
        poli: '',
        poli_id: '',
        penjamin: '',
        penjamin_id: '',
        nilai_embis_input: '0',
        sub_total_hidden: '0',
        embalase_total_hidden: '0',
        total_hidden: '0',
        note_apotek: '',
        tabel_apotek_harga_hidden: '[]',
    });

    const hitungBaris = baris.map((b) => ({
        nama: b.nama,
        kode: b.kode,
        harga: Number(b.harga) || 0,
        qty: Number(b.qty) || 0,
        total: (Number(b.harga) || 0) * (Number(b.qty) || 0),
    }));
    const subtotal = hitungBaris.reduce((j, b) => j + b.total, 0);
    const total = subtotal + embalase;

    const ubahBaris = (i: number, kunci: keyof BarisObat, nilai: string) =>
        setBaris((lama) => lama.map((b, j) => (j === i ? { ...b, [kunci]: nilai } : b)));

    const ambilKode = async (bebas: boolean) => {
        try {
            if (bebas) {
                const rm = await ambilJson<{ no_rm: string }>('/api/apotek/BeliBebas');
                const fk = await ambilJson<{ kode_faktur: string }>('/api/apotek/KodeFakturBeliBebas');
                form.setData((lama) => ({ ...lama, no_rm: rm.no_rm, faktur_apotek: fk.kode_faktur }));
            } else {
                const fk = await kirimJson<{ kode: string }>('/api/apotek/kodeFaktur', {});
                form.setData((lama) => ({ ...lama, faktur_apotek: fk.kode }));
            }
        } catch (e) {
            setToast({ pesan: e instanceof Error ? e.message : 'Gagal.', jenis: 'galat', kunci: Date.now() });
        }
    };

    const kirim = () => {
        form.transform((data) => ({
            ...data,
            sub_total_hidden: String(subtotal),
            embalase_total_hidden: String(embalase),
            total_hidden: String(total),
            tabel_apotek_harga_hidden: JSON.stringify(hitungBaris),
            dokter: props.dokter.find((d) => String(d.id) === data.dokter_id)?.nama ?? data.dokter,
            poli: props.poli.find((p) => String(p.id) === data.poli_id)?.nama ?? data.poli,
            penjamin: props.penjamin.find((p) => String(p.id) === data.penjamin_id)?.nama ?? data.penjamin,
        }));
        form.post('/apotek/add', { preserveScroll: true });
    };

    return (
        <AppLayout>
            <Flash />
            {toast ? (
                <ToastLokal
                    pesan={toast.pesan}
                    jenis={toast.jenis}
                    kunci={toast.kunci}
                    labelTutup={s.galatTutup}
                    onTutup={() => setToast(null)}
                />
            ) : null}
            <h1 className="mt-2 text-2xl font-bold">{props.title}</h1>

            {bolehBuat ? (
                <div className="mt-4">
                    <Panel judul={s.terbitFaktur}>
                        <form
                            className="px-4 py-4"
                            onSubmit={(e) => {
                                e.preventDefault();
                                kirim();
                            }}
                        >
                            <div className="grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
                                <Field label={s.nomorRm} error={form.errors.no_rm}>
                                    <input
                                        value={form.data.no_rm}
                                        onChange={(e) => form.setData('no_rm', e.target.value)}
                                        required
                                        className={inputCls}
                                    />
                                </Field>
                                <Field label={s.nama} error={form.errors.nama}>
                                    <input
                                        value={form.data.nama}
                                        onChange={(e) => form.setData('nama', e.target.value)}
                                        required
                                        className={inputCls}
                                    />
                                </Field>
                                <Field label={s.noRawat} error={form.errors.no_rawat}>
                                    <input
                                        value={form.data.no_rawat}
                                        onChange={(e) => form.setData('no_rawat', e.target.value)}
                                        className={inputCls}
                                    />
                                </Field>
                                <Field label={s.jenisResep} error={form.errors.resep}>
                                    <input
                                        value={form.data.resep}
                                        onChange={(e) => form.setData('resep', e.target.value)}
                                        required
                                        placeholder="RESEP / BEBAS"
                                        className={inputCls}
                                    />
                                </Field>
                                <Field label={s.kodeFaktur} error={form.errors.faktur_apotek}>
                                    <div className="flex gap-2">
                                        <input
                                            value={form.data.faktur_apotek}
                                            onChange={(e) => form.setData('faktur_apotek', e.target.value)}
                                            required
                                            className={inputCls}
                                        />
                                        <button
                                            type="button"
                                            className={`${btnSecondary} shrink-0`}
                                            onClick={() => ambilKode(false)}
                                        >
                                            {s.ambilKodeFaktur}
                                        </button>
                                    </div>
                                </Field>
                                <Field label={s.dokter} error={form.errors.dokter_id}>
                                    <select
                                        value={form.data.dokter_id}
                                        onChange={(e) => form.setData('dokter_id', e.target.value)}
                                        className={inputCls}
                                    >
                                        <option value="">{s.pilih}</option>
                                        {props.dokter.map((d) => (
                                            <option key={d.id} value={d.id}>
                                                {d.nama}
                                            </option>
                                        ))}
                                    </select>
                                </Field>
                                <Field label={s.poli} error={form.errors.poli_id}>
                                    <select
                                        value={form.data.poli_id}
                                        onChange={(e) => form.setData('poli_id', e.target.value)}
                                        className={inputCls}
                                    >
                                        <option value="">{s.pilih}</option>
                                        {props.poli.map((p) => (
                                            <option key={p.id} value={p.id}>
                                                {p.nama}
                                            </option>
                                        ))}
                                    </select>
                                </Field>
                                <Field label={s.penjamin} error={form.errors.penjamin_id}>
                                    <select
                                        value={form.data.penjamin_id}
                                        onChange={(e) => form.setData('penjamin_id', e.target.value)}
                                        required
                                        className={inputCls}
                                    >
                                        <option value="">{s.pilih}</option>
                                        {props.penjamin.map((p) => (
                                            <option key={p.id} value={p.id}>
                                                {p.nama}
                                            </option>
                                        ))}
                                    </select>
                                </Field>
                                <Field label={s.alamat} error={form.errors.alamat}>
                                    <input
                                        value={form.data.alamat}
                                        onChange={(e) => form.setData('alamat', e.target.value)}
                                        className={inputCls}
                                    />
                                </Field>
                                <Field label={s.embalaseLabel} error={form.errors.nilai_embis_input}>
                                    <input
                                        type="number"
                                        min={0}
                                        value={embalase || ''}
                                        onChange={(e) => {
                                            setEmbalase(Number(e.target.value));
                                            form.setData('nilai_embis_input', e.target.value);
                                        }}
                                        className={inputCls}
                                    />
                                </Field>
                                <Field label={s.catatanFaktur} error={form.errors.note_apotek}>
                                    <input
                                        value={form.data.note_apotek}
                                        onChange={(e) => form.setData('note_apotek', e.target.value)}
                                        className={inputCls}
                                    />
                                </Field>
                                <div className="flex items-end">
                                    <button type="button" className={btnSecondary} onClick={() => ambilKode(true)}>
                                        Beli Bebas (BBS)
                                    </button>
                                </div>
                            </div>

                            <h3 className="mt-5 text-sm font-semibold">{s.barisObat}</h3>
                            <div className="mt-2 space-y-2">
                                {baris.map((b, i) => (
                                    <div
                                        key={i}
                                        className="grid items-end gap-2 sm:grid-cols-[1fr_1fr_9rem_7rem_9rem_auto]"
                                    >
                                        <Field label={i === 0 ? s.namaObat : ''}>
                                            <input
                                                value={b.nama}
                                                onChange={(e) => ubahBaris(i, 'nama', e.target.value)}
                                                required
                                                aria-label={s.namaObat}
                                                className={inputCls}
                                            />
                                        </Field>
                                        <Field label={i === 0 ? s.kodeObatLabel : ''}>
                                            <input
                                                value={b.kode}
                                                onChange={(e) => ubahBaris(i, 'kode', e.target.value)}
                                                aria-label={s.kodeObatLabel}
                                                className={inputCls}
                                            />
                                        </Field>
                                        <Field label={i === 0 ? s.harga : ''}>
                                            <input
                                                type="number"
                                                min={0}
                                                value={b.harga}
                                                onChange={(e) => ubahBaris(i, 'harga', e.target.value)}
                                                required
                                                aria-label={s.harga}
                                                className={inputCls}
                                            />
                                        </Field>
                                        <Field label={i === 0 ? s.qtyLabel : ''}>
                                            <input
                                                type="number"
                                                min={0}
                                                step="any"
                                                value={b.qty}
                                                onChange={(e) => ubahBaris(i, 'qty', e.target.value)}
                                                required
                                                aria-label={s.qtyLabel}
                                                className={inputCls}
                                            />
                                        </Field>
                                        <div className="pb-2 text-right text-sm whitespace-nowrap">
                                            {rupiah(hitungBaris[i].total)}
                                        </div>
                                        <button
                                            type="button"
                                            aria-label={s.hapus}
                                            className="pb-2 text-stone-400 hover:text-red-600"
                                            disabled={baris.length === 1}
                                            onClick={() => setBaris((lama) => lama.filter((_, j) => j !== i))}
                                        >
                                            <i className="fa-solid fa-trash" aria-hidden="true" />
                                        </button>
                                    </div>
                                ))}
                            </div>
                            <button
                                type="button"
                                className={`${btnSecondary} mt-2`}
                                onClick={() => setBaris((lama) => [...lama, barisKosong()])}
                            >
                                <i className="fa-solid fa-plus" aria-hidden="true" /> {s.tambahItem}
                            </button>

                            <div className="mt-5 flex flex-wrap items-center justify-end gap-2 border-t border-stone-100 pt-4 dark:border-stone-800">
                                <span className="mr-auto text-sm text-stone-500">
                                    {s.subtotal}:{' '}
                                    <strong className="text-stone-900 dark:text-stone-100">{rupiah(subtotal)}</strong>
                                    {' · '}
                                    {s.totalSeluruh}:{' '}
                                    <strong className="text-stone-900 dark:text-stone-100">{rupiah(total)}</strong>
                                </span>
                                <button type="submit" className={btnPrimary} disabled={form.processing}>
                                    {form.processing ? s.memproses : s.terbitFaktur}
                                </button>
                            </div>
                        </form>
                    </Panel>
                </div>
            ) : null}

            <div className="mt-4 grid gap-4 xl:grid-cols-2">
                <Panel judul={s.stokApotek}>
                    <div className="max-h-96 overflow-y-auto">
                        <table className="w-full text-left text-sm">
                            <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                                <tr>
                                    <th className={thCls}>{s.namaObat}</th>
                                    <th className={`${thCls} text-right`}>{s.jumlah}</th>
                                    <th className={thCls}>{s.kadaluarsa}</th>
                                </tr>
                            </thead>
                            <tbody>
                                {props.stok.map((st) => (
                                    <tr
                                        key={st.id}
                                        className="border-b border-stone-100 last:border-0 dark:border-stone-800"
                                    >
                                        <td className="px-3 py-2.5">
                                            {st.nama_obat}
                                            <span className="block text-xs text-stone-500">{st.kode_obat}</span>
                                        </td>
                                        <td className="px-3 py-2.5 text-right whitespace-nowrap">
                                            {st.qty} {st.satuan}
                                        </td>
                                        <td className="px-3 py-2.5 whitespace-nowrap">{st.expired}</td>
                                    </tr>
                                ))}
                                {props.stok.length === 0 ? (
                                    <tr>
                                        <td colSpan={3} className="px-4 py-8 text-center text-stone-500">
                                            {s.belumAdaData}
                                        </td>
                                    </tr>
                                ) : null}
                            </tbody>
                        </table>
                    </div>
                </Panel>
                <Panel judul={s.stokTerbukaBhp}>
                    <div className="max-h-96 overflow-y-auto">
                        <table className="w-full text-left text-sm">
                            <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                                <tr>
                                    <th className={thCls}>{s.namaObat}</th>
                                    <th className={`${thCls} text-right`}>{s.volumeLabel}</th>
                                    <th className={thCls}>{s.kadaluarsa}</th>
                                </tr>
                            </thead>
                            <tbody>
                                {props.stok_terbuka.map((st) => (
                                    <tr
                                        key={st.id}
                                        className="border-b border-stone-100 last:border-0 dark:border-stone-800"
                                    >
                                        <td className="px-3 py-2.5">
                                            {st.nama_obat}
                                            <span className="block text-xs text-stone-500">{st.kode_obat}</span>
                                        </td>
                                        <td className="px-3 py-2.5 text-right whitespace-nowrap">
                                            {st.volume} {st.satuan}
                                        </td>
                                        <td className="px-3 py-2.5 whitespace-nowrap">{st.tanggal_kadaluarsa}</td>
                                    </tr>
                                ))}
                                {props.stok_terbuka.length === 0 ? (
                                    <tr>
                                        <td colSpan={3} className="px-4 py-8 text-center text-stone-500">
                                            {s.belumAdaData}
                                        </td>
                                    </tr>
                                ) : null}
                            </tbody>
                        </table>
                    </div>
                </Panel>
            </div>
        </AppLayout>
    );
}
