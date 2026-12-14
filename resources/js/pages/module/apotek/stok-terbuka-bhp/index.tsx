import { router, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { kirimJson, kirimJsonMetode } from '../../../../api';
import { kamus } from '../../../../bahasa';
import {
    btnDanger,
    btnPrimary,
    btnSecondary,
    Field,
    Flash,
    inputCls,
    ToastLokal,
} from '../../../../components/Controls';
import { Panel, thCls } from '../../../../components/Keuangan';
import AppLayout from '../../../../layouts/AppLayout';
import type { SharedProps } from '../../../../types';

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
    stok_terbuka: StokTerbuka[];
    obat: unknown[];
}

interface UbahForm {
    volume: string;
    ukuran: string;
    satuan: string;
    tanggal_kadaluarsa: string;
}

export default function StokTerbukaBhp(props: Props) {
    const page = usePage<SharedProps>();
    const s = kamus[page.props.tampilan.bahasa];

    const [kodeObat, setKodeObat] = useState('');
    const [namaObat, setNamaObat] = useState('');
    const [volume, setVolume] = useState('');
    const [satuan, setSatuan] = useState('');
    const [ubah, setUbah] = useState<Record<number, UbahForm>>({});
    const [toast, setToast] = useState<{ pesan: string; jenis: 'sukses' | 'galat'; kunci: number } | null>(null);
    const [sibuk, setSibuk] = useState(false);

    const tampilkan = (pesan: string, jenis: 'sukses' | 'galat' = 'sukses') =>
        setToast({ pesan, jenis, kunci: Date.now() });

    const jalankan = async (aksi: () => Promise<unknown>, pesan: string) => {
        setSibuk(true);
        try {
            const hasil = (await aksi()) as { message?: string; status?: string } | undefined;
            if (hasil?.status === 'warning' && hasil.message) tampilkan(hasil.message, 'galat');
            else tampilkan(pesan);
            router.reload();
        } catch (e) {
            tampilkan(e instanceof Error ? e.message : 'Gagal.', 'galat');
        } finally {
            setSibuk(false);
        }
    };

    const nilaiUbah = (st: StokTerbuka): UbahForm =>
        ubah[st.id] ?? {
            volume: String(st.volume),
            ukuran: String(st.ukuran),
            satuan: st.satuan,
            tanggal_kadaluarsa: st.tanggal_kadaluarsa,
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
            <h1 className="mt-2 text-2xl font-bold">{s.stokTerbukaBhp}</h1>

            <div className="mt-4">
                <Panel judul={s.tambah}>
                    <form
                        className="px-4 py-4"
                        onSubmit={(e) => {
                            e.preventDefault();
                            void jalankan(
                                () =>
                                    kirimJson('/apotek/stok-terbuka', {
                                        kode_obat: kodeObat,
                                        nama_obat: namaObat,
                                        volume: Number(volume),
                                        satuan,
                                    }),
                                'Stok terbuka berhasil ditambahkan',
                            );
                        }}
                    >
                        <div className="grid gap-4 sm:grid-cols-2 xl:grid-cols-5">
                            <Field label={s.kodeObatLabel}>
                                <input
                                    value={kodeObat}
                                    onChange={(e) => setKodeObat(e.target.value)}
                                    required
                                    className={inputCls}
                                />
                            </Field>
                            <Field label={s.namaObat}>
                                <input
                                    value={namaObat}
                                    onChange={(e) => setNamaObat(e.target.value)}
                                    required
                                    className={inputCls}
                                />
                            </Field>
                            <Field label={s.volumeLabel}>
                                <input
                                    type="number"
                                    min={0}
                                    step="any"
                                    value={volume}
                                    onChange={(e) => setVolume(e.target.value)}
                                    required
                                    className={inputCls}
                                />
                            </Field>
                            <Field label={s.satuan}>
                                <input
                                    value={satuan}
                                    onChange={(e) => setSatuan(e.target.value)}
                                    required
                                    className={inputCls}
                                />
                            </Field>
                            <div className="flex items-end">
                                <button type="submit" className={btnPrimary} disabled={sibuk}>
                                    {sibuk ? s.memproses : s.simpan}
                                </button>
                            </div>
                        </div>
                    </form>
                </Panel>
            </div>

            <div className="mt-4">
                <Panel judul={s.stokTerbukaBhp}>
                    <div className="overflow-x-auto">
                        <table className="w-full text-left text-sm">
                            <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                                <tr>
                                    <th className={thCls}>{s.namaObat}</th>
                                    <th className={thCls}>{s.volumeLabel}</th>
                                    <th className={thCls}>{s.ukuranLabel}</th>
                                    <th className={thCls}>{s.satuan}</th>
                                    <th className={thCls}>{s.kadaluarsa}</th>
                                    <th className={`${thCls} text-right`}>{s.aksi}</th>
                                </tr>
                            </thead>
                            <tbody>
                                {props.stok_terbuka.map((st) => {
                                    const u = nilaiUbah(st);
                                    const setU = (kunci: keyof UbahForm, nilai: string) =>
                                        setUbah((lama) => ({ ...lama, [st.id]: { ...u, [kunci]: nilai } }));
                                    return (
                                        <tr
                                            key={st.id}
                                            className="border-b border-stone-100 last:border-0 dark:border-stone-800"
                                        >
                                            <td className="px-3 py-3">
                                                {st.nama_obat}
                                                <span className="block text-xs text-stone-500">{st.kode_obat}</span>
                                            </td>
                                            <td className="px-3 py-3">
                                                <input
                                                    type="number"
                                                    min={0}
                                                    step="any"
                                                    value={u.volume}
                                                    onChange={(e) => setU('volume', e.target.value)}
                                                    aria-label={s.volumeLabel}
                                                    className={`${inputCls} w-24`}
                                                />
                                            </td>
                                            <td className="px-3 py-3">
                                                <input
                                                    type="number"
                                                    min={0}
                                                    step="any"
                                                    value={u.ukuran}
                                                    onChange={(e) => setU('ukuran', e.target.value)}
                                                    aria-label={s.ukuranLabel}
                                                    className={`${inputCls} w-24`}
                                                />
                                            </td>
                                            <td className="px-3 py-3">
                                                <input
                                                    value={u.satuan}
                                                    onChange={(e) => setU('satuan', e.target.value)}
                                                    aria-label={s.satuan}
                                                    className={`${inputCls} w-24`}
                                                />
                                            </td>
                                            <td className="px-3 py-3 whitespace-nowrap">
                                                <input
                                                    type="date"
                                                    value={u.tanggal_kadaluarsa}
                                                    onChange={(e) => setU('tanggal_kadaluarsa', e.target.value)}
                                                    aria-label={s.kadaluarsa}
                                                    className={`${inputCls} w-auto`}
                                                />
                                            </td>
                                            <td className="px-3 py-3">
                                                <span className="flex items-center justify-end gap-1.5">
                                                    <button
                                                        type="button"
                                                        className={btnSecondary}
                                                        disabled={sibuk}
                                                        onClick={() =>
                                                            void jalankan(
                                                                () =>
                                                                    kirimJsonMetode(
                                                                        'PUT',
                                                                        `/apotek/stok-terbuka/${st.id}`,
                                                                        {
                                                                            volume: Number(u.volume),
                                                                            ukuran: Number(u.ukuran),
                                                                            satuan: u.satuan,
                                                                            tanggal_kadaluarsa: u.tanggal_kadaluarsa,
                                                                        },
                                                                    ),
                                                                'Stok terbuka berhasil diperbarui',
                                                            )
                                                        }
                                                    >
                                                        {s.simpan}
                                                    </button>
                                                    <button
                                                        type="button"
                                                        className={btnSecondary}
                                                        disabled={sibuk}
                                                        onClick={() =>
                                                            void jalankan(
                                                                () =>
                                                                    kirimJson(
                                                                        `/apotek/stok-terbuka/${st.id}/isi-ulang`,
                                                                        {},
                                                                    ),
                                                                'Stok terbuka berhasil diisi ulang',
                                                            )
                                                        }
                                                    >
                                                        {s.isiUlangStok}
                                                    </button>
                                                    <button
                                                        type="button"
                                                        className={btnDanger}
                                                        disabled={sibuk}
                                                        onClick={() =>
                                                            void jalankan(
                                                                () =>
                                                                    kirimJsonMetode(
                                                                        'DELETE',
                                                                        `/apotek/stok-terbuka/${st.id}`,
                                                                    ),
                                                                'Stok terbuka berhasil dihapus',
                                                            )
                                                        }
                                                    >
                                                        {s.hapus}
                                                    </button>
                                                </span>
                                            </td>
                                        </tr>
                                    );
                                })}
                                {props.stok_terbuka.length === 0 ? (
                                    <tr>
                                        <td colSpan={6} className="px-4 py-10 text-center text-stone-500">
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
