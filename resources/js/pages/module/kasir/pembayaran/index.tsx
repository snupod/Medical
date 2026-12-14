import { Link, usePage } from '@inertiajs/react';
import { useMemo, useState } from 'react';

import { kamus } from '../../../../bahasa';
import { kirimJson } from '../../../../api';
import { btnPrimary, btnSecondary, Field, Flash, inputCls, ToastLokal } from '../../../../components/Controls';
import { angka, KartuAngka, rupiah, thCls } from '../../../../components/Keuangan';
import AppLayout from '../../../../layouts/AppLayout';
import type { SharedProps } from '../../../../types';

interface Rincian {
    id: number;
    nama_obat_tindakan: string | null;
    harga_obat_tindakan: unknown;
    pelaksana: string | null;
    qty: unknown;
    subtotal: unknown;
    nama_diskon: string | null;
    harga_diskon: unknown;
    total: unknown;
}

interface Opsi {
    id: number;
    nama: string;
}

interface TindakanTambahan {
    id: number;
    nama: string;
    kategori: number | null;
    tarif_perawat: number;
    tarif_dokter: number;
}

interface PasienIdentitas {
    pasien_id: number | null;
    no_rm: string;
    nama: string;
    sex: string | null;
    usia: string | null;
    alamat: string | null;
    poli_id: number | null;
    poli: string;
    dokter_id: number | null;
    dokter: string | null;
    jenis_perawatan: string;
    penjamin_id: number | null;
    penjamin: string;
}

interface Props {
    title: string;
    kode_faktur: string;
    no_rawat: string | null;
    pasien: PasienIdentitas | null;
    apotek: unknown;
    apotekTabel: unknown[];
    tindakan: unknown;
    tindakanTabel: Rincian[];
    penjamin: Opsi[];
    bank: Opsi[];
    asuransi: Opsi[];
    tindakanTambahan: { perawatan_kategori: Opsi[]; perawatan_tindakan: TindakanTambahan[] };
}

interface BarisTambah {
    nama: string;
    harga: number;
}

const METODE = ['cash', 'debit', 'qris', 'transfer', 'kartu_kredit'];

export default function Pembayaran(props: Props) {
    const page = usePage<SharedProps>();
    const s = kamus[page.props.tampilan.bahasa];
    const bolehBayar = page.props.auth.permissions.includes('kasir.transaksi');

    const rincianAwal = useMemo(
        () =>
            props.tindakanTabel.map((r) =>
                r.nama_diskon
                    ? { nama: r.nama_diskon, harga: angka(r.harga_diskon), qty: 1, total: angka(r.total), diskon: true }
                    : {
                          nama: r.nama_obat_tindakan ?? '-',
                          harga: angka(r.harga_obat_tindakan),
                          qty: Math.max(1, angka(r.qty)),
                          total: angka(r.total),
                          diskon: false,
                      },
            ),
        [props.tindakanTabel],
    );

    const [tambah, setTambah] = useState<BarisTambah[]>([]);
    const [cari, setCari] = useState('');
    const [potongan, setPotongan] = useState(0);
    const [administrasi, setAdministrasi] = useState(0);
    const [materai, setMaterai] = useState(0);
    const [metode1, setMetode1] = useState('cash');
    const [nominal1, setNominal1] = useState(0);
    const [metode2, setMetode2] = useState('');
    const [nominal2, setNominal2] = useState(0);
    const [metode3, setMetode3] = useState('');
    const [nominal3, setNominal3] = useState(0);

    // Identitas dari prop `pasien` (faktur kasir/apotek/kunjungan); tetap bisa dikoreksi kasir.
    const identitas = props.pasien;
    const [noRm, setNoRm] = useState(identitas?.no_rm ?? '');
    const [nama, setNama] = useState(identitas?.nama ?? '');
    const [poli, setPoli] = useState(identitas?.poli ?? '');
    const [penjamin, setPenjamin] = useState(identitas?.penjamin ?? '');
    const [jenisPerawatan, setJenisPerawatan] = useState(
        identitas?.jenis_perawatan === 'RAWAT INAP' ? 'RAWAT INAP' : 'RAWAT JALAN',
    );

    const [toast, setToast] = useState<{ pesan: string; jenis: 'sukses' | 'galat'; kunci: number } | null>(null);
    const [memproses, setMemproses] = useState(false);

    const baris = useMemo(
        () => [
            ...rincianAwal,
            ...tambah.map((t) => ({ nama: t.nama, harga: t.harga, qty: 1, total: t.harga, diskon: false })),
        ],
        [rincianAwal, tambah],
    );
    const subtotalBaris = baris.reduce((j, b) => j + (b.diskon ? -b.total : b.harga * Math.max(1, b.qty)), 0);
    const total = Math.max(0, subtotalBaris - potongan + administrasi + materai);
    const dibayar = nominal1 + nominal2 + nominal3;
    const kembalian = Math.max(0, dibayar - total);
    const kurang = Math.max(0, total - dibayar);

    const pilihanTindakan = (props.tindakanTambahan?.perawatan_tindakan ?? []).filter((t) =>
        t.nama.toLowerCase().includes(cari.trim().toLowerCase()),
    );

    const kirim = async () => {
        setMemproses(true);
        try {
            await kirimJson('/kasir/add', {
                kode_faktur: props.kode_faktur,
                no_rawat: props.no_rawat,
                pasien_id: identitas?.pasien_id ?? undefined,
                no_rm: noRm,
                nama,
                sex: identitas?.sex ?? undefined,
                usia: identitas?.usia ?? undefined,
                alamat: identitas?.alamat ?? undefined,
                poli_id: identitas?.poli_id ?? undefined,
                poli,
                dokter_id: identitas?.dokter_id ?? undefined,
                dokter: identitas?.dokter ?? undefined,
                jenis_perawatan: jenisPerawatan,
                penjamin_id: props.penjamin.find((p) => p.nama === penjamin)?.id ?? identitas?.penjamin_id ?? undefined,
                penjamin: penjamin || (props.penjamin[0]?.nama ?? '-'),
                data: JSON.stringify({
                    tindakan: baris
                        .filter((b) => !b.diskon)
                        .map((b) => ({ jenis_tindakan: b.nama, harga: b.harga, total: b.total })),
                    apotek: [],
                    diskon: baris
                        .filter((b) => b.diskon)
                        .map((b) => ({ nama: b.nama, harga: b.harga, nilai: b.total })),
                }),
                potongan_harga: potongan,
                administrasi,
                materai,
                total,
                payment_method_1: metode1,
                payment_nominal_1: nominal1,
                payment_method_2: metode2 || undefined,
                payment_nominal_2: metode2 ? nominal2 : undefined,
                payment_method_3: metode3 || undefined,
                payment_nominal_3: metode3 ? nominal3 : undefined,
            });
            setToast({ pesan: 'Pembayaran kasir berhasil dilakukan.', jenis: 'sukses', kunci: Date.now() });
        } catch (e) {
            setToast({
                pesan: e instanceof Error ? e.message : 'Pembayaran gagal.',
                jenis: 'galat',
                kunci: Date.now(),
            });
        } finally {
            setMemproses(false);
        }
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
            <div className="flex flex-wrap items-end justify-between gap-3">
                <div>
                    <h1 className="mt-2 text-2xl font-bold">{props.title}</h1>
                    <p className="mt-1 text-sm text-stone-500">
                        {s.kodeFaktur}:{' '}
                        <span className="font-medium text-stone-800 dark:text-stone-100">{props.kode_faktur}</span>
                        {props.no_rawat ? ` · ${s.noRawat}: ${props.no_rawat}` : ''}
                    </p>
                </div>
                <Link href="/kasir" className={btnSecondary}>
                    {s.kembali}
                </Link>
            </div>

            <div className="mt-4 grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
                <KartuAngka judul={s.subtotal} isi={rupiah(subtotalBaris)} />
                <KartuAngka judul={s.totalSeluruh} isi={rupiah(total)} />
                <KartuAngka judul={s.kembalian} isi={rupiah(kembalian)} />
                <KartuAngka
                    judul={s.kekurangan}
                    isi={rupiah(kurang)}
                    sub={kurang > 0 ? s.pembayaranKasir : undefined}
                />
            </div>

            <section className="mt-4 overflow-hidden rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <div className="border-b border-stone-100 px-4 py-3 dark:border-stone-800">
                    <h2 className="text-sm font-semibold">{s.rincianTagihan}</h2>
                </div>
                <div className="overflow-x-auto">
                    <table className="w-full text-left text-sm">
                        <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                            <tr>
                                <th className={thCls}>{s.namaPemeriksaan}</th>
                                <th className={`${thCls} text-right`}>{s.harga}</th>
                                <th className={`${thCls} text-right`}>{s.qtyLabel}</th>
                                <th className={`${thCls} text-right`}>{s.subtotal}</th>
                            </tr>
                        </thead>
                        <tbody className="[&>tr:nth-child(even)]:bg-stone-50/60 dark:[&>tr:nth-child(even)]:bg-stone-800/40">
                            {props.tindakanTabel.map((r) => (
                                <tr
                                    key={r.id}
                                    className="border-b border-stone-100 last:border-0 dark:border-stone-800"
                                >
                                    <td className="px-3 py-3">
                                        {r.nama_diskon ?? r.nama_obat_tindakan ?? '—'}
                                        {r.nama_diskon ? (
                                            <span className="ml-2 rounded-full bg-amber-50 px-2 py-0.5 text-[11px] font-medium text-amber-700 dark:bg-amber-900/40 dark:text-amber-200">
                                                {s.jenisDiskon}
                                            </span>
                                        ) : null}
                                    </td>
                                    <td className="px-3 py-3 text-right whitespace-nowrap">
                                        {rupiah(r.nama_diskon ? angka(r.harga_diskon) : angka(r.harga_obat_tindakan))}
                                    </td>
                                    <td className="px-3 py-3 text-right">{angka(r.qty) || 1}</td>
                                    <td className="px-3 py-3 text-right whitespace-nowrap">
                                        {r.nama_diskon ? `-${rupiah(angka(r.total))}` : rupiah(angka(r.total))}
                                    </td>
                                </tr>
                            ))}
                            {tambah.map((t, i) => (
                                <tr
                                    key={`baru-${i}`}
                                    className="border-b border-stone-100 last:border-0 dark:border-stone-800"
                                >
                                    <td className="px-3 py-3">{t.nama}</td>
                                    <td className="px-3 py-3 text-right whitespace-nowrap">{rupiah(t.harga)}</td>
                                    <td className="px-3 py-3 text-right">1</td>
                                    <td className="px-3 py-3 text-right whitespace-nowrap">
                                        <span className="flex items-center justify-end gap-2">
                                            {rupiah(t.harga)}
                                            <button
                                                type="button"
                                                aria-label={s.hapus}
                                                className="text-stone-400 hover:text-red-600"
                                                onClick={() => setTambah((lama) => lama.filter((_, j) => j !== i))}
                                            >
                                                <i className="fa-solid fa-trash" aria-hidden="true" />
                                            </button>
                                        </span>
                                    </td>
                                </tr>
                            ))}
                            {baris.length === 0 ? (
                                <tr>
                                    <td colSpan={4} className="px-4 py-10 text-center text-stone-500">
                                        {s.belumAdaData}
                                    </td>
                                </tr>
                            ) : null}
                        </tbody>
                    </table>
                </div>
                <div className="flex flex-wrap items-end gap-3 border-t border-stone-100 px-4 py-3 dark:border-stone-800">
                    <div className="relative w-full max-w-sm">
                        <input
                            value={cari}
                            onChange={(e) => setCari(e.target.value)}
                            placeholder={s.cariTindakan}
                            aria-label={s.tindakanTambahanLabel}
                            className={inputCls}
                        />
                        {cari.trim() ? (
                            <div className="absolute z-20 mt-1 max-h-56 w-full overflow-y-auto rounded-md border border-stone-200 bg-white shadow-lg dark:border-stone-700 dark:bg-stone-900">
                                {pilihanTindakan.slice(0, 20).map((t) => (
                                    <button
                                        key={t.id}
                                        type="button"
                                        className="flex w-full items-center justify-between gap-2 px-3 py-2 text-left text-sm hover:bg-stone-50 dark:hover:bg-stone-800"
                                        onClick={() =>
                                            setTambah((lama) => [
                                                ...lama,
                                                { nama: t.nama, harga: t.tarif_perawat + t.tarif_dokter },
                                            ])
                                        }
                                    >
                                        <span>{t.nama}</span>
                                        <span className="text-xs whitespace-nowrap text-stone-500">
                                            {rupiah(t.tarif_perawat + t.tarif_dokter)}
                                        </span>
                                    </button>
                                ))}
                                {pilihanTindakan.length === 0 ? (
                                    <p className="px-3 py-2 text-sm text-stone-500">{s.belumAdaData}</p>
                                ) : null}
                            </div>
                        ) : null}
                    </div>
                    <span className="text-xs text-stone-500">
                        {s.tambahTindakanLagi}: {s.tindakanTambahanLabel}
                    </span>
                </div>
            </section>

            <section className="mt-4 rounded-lg border border-stone-200 bg-white px-4 py-4 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <div className="grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
                    <Field label={s.nomorRm}>
                        <input value={noRm} onChange={(e) => setNoRm(e.target.value)} required className={inputCls} />
                    </Field>
                    <Field label={s.pasien}>
                        <input value={nama} onChange={(e) => setNama(e.target.value)} required className={inputCls} />
                    </Field>
                    <Field label={s.poli}>
                        <input value={poli} onChange={(e) => setPoli(e.target.value)} required className={inputCls} />
                    </Field>
                    <Field label={s.penjamin}>
                        <select value={penjamin} onChange={(e) => setPenjamin(e.target.value)} className={inputCls}>
                            <option value="">{s.pilih}</option>
                            {props.penjamin.map((p) => (
                                <option key={p.id} value={p.nama}>
                                    {p.nama}
                                </option>
                            ))}
                        </select>
                    </Field>
                    <Field label={s.jenisKunjungan}>
                        <select
                            value={jenisPerawatan}
                            onChange={(e) => setJenisPerawatan(e.target.value)}
                            className={inputCls}
                        >
                            <option value="RAWAT JALAN">{s.rawatJalan}</option>
                            <option value="RAWAT INAP">{s.rawatInap}</option>
                        </select>
                    </Field>
                    <Field label={s.potonganHarga}>
                        <input
                            type="number"
                            min={0}
                            value={potongan || ''}
                            onChange={(e) => setPotongan(Number(e.target.value))}
                            className={inputCls}
                        />
                    </Field>
                    <Field label={s.administrasiLabel}>
                        <input
                            type="number"
                            min={0}
                            value={administrasi || ''}
                            onChange={(e) => setAdministrasi(Number(e.target.value))}
                            className={inputCls}
                        />
                    </Field>
                    <Field label={s.materai}>
                        <input
                            type="number"
                            min={0}
                            value={materai || ''}
                            onChange={(e) => setMaterai(Number(e.target.value))}
                            className={inputCls}
                        />
                    </Field>
                </div>

                <h3 className="mt-5 text-sm font-semibold">{s.metodeBayar}</h3>
                <div className="mt-2 grid gap-4 sm:grid-cols-2 xl:grid-cols-3">
                    {[
                        {
                            metode: metode1,
                            setMetode: setMetode1,
                            nominal: nominal1,
                            setNominal: setNominal1,
                            wajib: true,
                        },
                        {
                            metode: metode2,
                            setMetode: setMetode2,
                            nominal: nominal2,
                            setNominal: setNominal2,
                            wajib: false,
                        },
                        {
                            metode: metode3,
                            setMetode: setMetode3,
                            nominal: nominal3,
                            setNominal: setNominal3,
                            wajib: false,
                        },
                    ].map((kanal, i) => (
                        <div key={i} className="grid grid-cols-2 gap-2">
                            <select
                                value={kanal.metode}
                                onChange={(e) => kanal.setMetode(e.target.value)}
                                aria-label={`${s.metodeBayar} ${i + 1}`}
                                className={inputCls}
                            >
                                {kanal.wajib ? null : <option value="">—</option>}
                                {METODE.map((m) => (
                                    <option key={m} value={m}>
                                        {m}
                                    </option>
                                ))}
                            </select>
                            <input
                                type="number"
                                min={0}
                                value={kanal.nominal || ''}
                                onChange={(e) => kanal.setNominal(Number(e.target.value))}
                                aria-label={`${s.nominal} ${i + 1}`}
                                placeholder="0"
                                className={inputCls}
                            />
                        </div>
                    ))}
                </div>

                <div className="mt-5 flex flex-wrap items-center justify-end gap-2 border-t border-stone-100 pt-4 dark:border-stone-800">
                    <span className="mr-auto text-sm text-stone-500">
                        {s.totalSeluruh}:{' '}
                        <strong className="text-stone-900 dark:text-stone-100">{rupiah(total)}</strong>
                        {' · '}
                        {s.kembalian}:{' '}
                        <strong className="text-stone-900 dark:text-stone-100">{rupiah(kembalian)}</strong>
                    </span>
                    <button
                        type="button"
                        className={btnPrimary}
                        disabled={!bolehBayar || memproses || kurang > 0 || !noRm || !nama || !poli}
                        onClick={kirim}
                    >
                        {memproses ? s.memproses : s.bayarSekarang}
                    </button>
                </div>
            </section>
        </AppLayout>
    );
}
