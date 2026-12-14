import { router, usePage } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';

import { ambilJson, GalatApi, kirimJson } from '../../../../api';
import { kamus } from '../../../../bahasa';
import { btnPrimary, btnSecondary, Flash, inputCls, NomorHalaman, ToastLokal } from '../../../../components/Controls';
import AppLayout from '../../../../layouts/AppLayout';
import type { Paged, SharedProps } from '../../../../types';

interface BarisSurat {
    id: number;
    nomor: string;
    jenis: string;
    tanggal: string;
    detail: Record<string, unknown>;
    pendaftaran_id: number;
    pasien: { id: number; nama: string; no_rm: string } | null;
}

interface BarisPapanPilihan {
    id: number;
    nomor_rm: string;
    nomor_register: string;
    pasien: { nama: string; no_rm: string } | null;
}

interface PapanData {
    pendaftaran: BarisPapanPilihan[];
}

interface Props {
    surats: Paged<BarisSurat>;
}

function tanggalHariIni(): string {
    const sekarang = new Date();
    const bulan = String(sekarang.getMonth() + 1).padStart(2, '0');
    const hari = String(sekarang.getDate()).padStart(2, '0');
    return `${sekarang.getFullYear()}-${bulan}-${hari}`;
}

const JENIS_SURAT: Record<string, string[]> = {
    sakit: ['mulai', 'jumlah_hari', 'diagnosis'],
    sehat: ['kesimpulan'],
    kelahiran: ['tanggal_lahir', 'jenis_kelamin_bayi', 'induk'],
    opname: ['kesimpulan'],
    transfer: ['tujuan', 'diagnosis', 'kondisi_pindah'],
};

export default function SuratDaftar(props: Props) {
    const page = usePage<SharedProps>();
    const s = kamus[page.props.tampilan.bahasa];
    const { surats } = props;
    const bolehTerbitkan = page.props.auth.permissions.includes('surat.terbitkan');

    const [terbuka, setTerbuka] = useState(false);
    const [pendaftaranId, setPendaftaranId] = useState('');
    const [tanggalPapan, setTanggalPapan] = useState(tanggalHariIni());
    const [daftarPendaftaran, setDaftarPendaftaran] = useState<BarisPapanPilihan[]>([]);
    const [memuatPendaftaran, setMemuatPendaftaran] = useState(false);
    const [gagalMuatPendaftaran, setGagalMuatPendaftaran] = useState(false);
    const refMuatPendaftaran = useRef(0);
    const [jenis, setJenis] = useState('sakit');
    const [detail, setDetail] = useState<Record<string, string>>({});
    const [galat, setGalat] = useState('');
    const [mengirim, setMengirim] = useState(false);
    const [toast, setToast] = useState<{ pesan: string; kunci: number } | null>(null);

    const muatPendaftaran = async (tanggal: string) => {
        const token = ++refMuatPendaftaran.current;
        setMemuatPendaftaran(true);
        setGagalMuatPendaftaran(false);
        try {
            const balasan = await ambilJson<{ success: boolean; data: PapanData }>(
                `/api/pendaftaran/data?tanggal=${encodeURIComponent(tanggal)}`,
            );
            if (token !== refMuatPendaftaran.current) return;
            const daftar = balasan.data.pendaftaran ?? [];
            setDaftarPendaftaran(daftar);
            setPendaftaranId((lama) => (daftar.some((baris) => String(baris.id) === lama) ? lama : ''));
        } catch {
            if (token !== refMuatPendaftaran.current) return;
            setDaftarPendaftaran([]);
            setGagalMuatPendaftaran(true);
            setPendaftaranId('');
        } finally {
            if (token === refMuatPendaftaran.current) setMemuatPendaftaran(false);
        }
    };

    useEffect(() => {
        if (!terbuka) return;
        const timer = window.setTimeout(() => {
            void muatPendaftaran(tanggalPapan);
        }, 300);
        return () => {
            window.clearTimeout(timer);
            refMuatPendaftaran.current++;
        };
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, [terbuka, tanggalPapan]);

    const labelDetail = (kolom: string): string => {
        const map: Record<string, string> = {
            mulai: s.mulai,
            jumlah_hari: s.jumlahHari,
            diagnosis: s.diagnosis,
            kesimpulan: s.kesimpulan,
            tanggal_lahir: s.tanggalLahir,
            jenis_kelamin_bayi: s.jenisKelaminBayi,
            induk: s.induk,
            tujuan: s.tujuan,
            kondisi_pindah: s.kondisiPindah,
        };
        return map[kolom] ?? kolom;
    };

    const terbitkan = async () => {
        const wajib = JENIS_SURAT[jenis] ?? [];
        const isiDetail: Record<string, unknown> = {};
        for (const kolom of wajib) {
            const nilai = detail[kolom] ?? '';
            isiDetail[kolom] = kolom === 'jumlah_hari' ? Number(nilai) || 0 : nilai;
        }
        setMengirim(true);
        setGalat('');
        try {
            const balasan = await kirimJson<{ success: boolean; message: string }>('/pelayanan/surat', {
                pendaftaran_id: Number(pendaftaranId),
                jenis,
                detail: isiDetail,
            });
            setTerbuka(false);
            setToast({ pesan: balasan.message, kunci: Date.now() });
            router.reload();
        } catch (e) {
            setGalat(e instanceof GalatApi ? e.message : 'Permintaan gagal.');
        } finally {
            setMengirim(false);
        }
    };

    const th = 'px-3 py-3 text-left text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400';

    return (
        <AppLayout>
            <Flash />
            <div className="flex flex-wrap items-end justify-between gap-3">
                <div>
                    <h1 className="mt-2 text-2xl font-bold">{s.suratMedis}</h1>
                    <p className="mt-1 text-sm text-stone-500">
                        {s.halamanDari
                            .replace('{a}', String(surats.current_page))
                            .replace('{b}', String(surats.last_page))
                            .replace('{n}', String(surats.total))}
                    </p>
                </div>
                {bolehTerbitkan ? (
                    <button type="button" className={btnPrimary} onClick={() => setTerbuka(true)}>
                        <i className="fa-solid fa-file-medical" aria-hidden="true" />
                        {s.terbitkanSurat}
                    </button>
                ) : null}
            </div>

            <section className="mt-4 overflow-hidden rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <table className="w-full table-fixed text-left text-sm">
                    <colgroup>
                        <col className="w-[16%]" />
                        <col className="w-[12%]" />
                        <col className="w-[14%]" />
                        <col className="w-[20%]" />
                        <col />
                    </colgroup>
                    <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                        <tr>
                            <th className={th}>{s.nomor}</th>
                            <th className={th}>{s.jenisSurat}</th>
                            <th className={th}>{s.tanggal}</th>
                            <th className={th}>{s.pasien}</th>
                            <th className={th}>{s.catatan}</th>
                        </tr>
                    </thead>
                    <tbody className="[&>tr:nth-child(even)]:bg-stone-50/60 dark:[&>tr:nth-child(even)]:bg-stone-800/40">
                        {surats.data.map((su) => (
                            <tr
                                key={su.id}
                                className="border-b border-stone-100 last:border-0 hover:bg-stone-100/80 dark:border-stone-800 dark:hover:bg-stone-800/70"
                            >
                                <td className="px-3 py-3 font-mono text-xs break-all">{su.nomor}</td>
                                <td className="px-3 py-3">{su.jenis}</td>
                                <td className="px-3 py-3 whitespace-nowrap">{su.tanggal.slice(0, 10)}</td>
                                <td className="px-3 py-3 break-words">
                                    {su.pasien ? `${su.pasien.nama} (${su.pasien.no_rm})` : '—'}
                                </td>
                                <td className="px-3 py-3 text-xs break-words text-stone-600 dark:text-stone-300">
                                    {Object.entries(su.detail ?? {})
                                        .map(([k, v]) => `${k}: ${String(v)}`)
                                        .join(' · ') || '—'}
                                </td>
                            </tr>
                        ))}
                        {surats.data.length === 0 ? (
                            <tr>
                                <td colSpan={5} className="px-4 py-10 text-center text-stone-500">
                                    {s.belumAdaData}
                                </td>
                            </tr>
                        ) : null}
                    </tbody>
                </table>
                <div className="flex flex-wrap items-center justify-between gap-2 border-t border-stone-200 px-4 py-3 text-sm text-stone-600 dark:border-stone-800 dark:text-stone-300">
                    <span>
                        {s.halamanDari
                            .replace('{a}', String(surats.current_page))
                            .replace('{b}', String(surats.last_page))
                            .replace('{n}', String(surats.total))}
                    </span>
                    <NomorHalaman
                        aktif={surats.current_page}
                        total={surats.last_page}
                        onPilih={(n) => router.visit(`/pelayanan/surat?page=${n}`, { preserveScroll: true })}
                    />
                </div>
            </section>

            {terbuka ? (
                <div
                    className="fixed inset-0 z-50 flex items-center justify-center bg-black/40 px-4 py-4"
                    onMouseDown={(e) => {
                        if (e.target === e.currentTarget) setTerbuka(false);
                    }}
                >
                    <div
                        role="dialog"
                        aria-modal="true"
                        aria-label={s.terbitkanSurat}
                        className="flex max-h-[calc(100vh-2rem)] w-full max-w-lg flex-col overflow-hidden rounded-xl bg-white shadow-2xl dark:bg-stone-900"
                    >
                        <div className="flex items-center justify-between gap-3 border-b border-stone-100 px-5 py-4 dark:border-stone-800">
                            <h2 className="font-semibold">{s.terbitkanSurat}</h2>
                            <button
                                type="button"
                                onClick={() => setTerbuka(false)}
                                aria-label={s.tutup}
                                className="cursor-pointer rounded-md p-1 text-stone-400 hover:bg-stone-50 hover:text-stone-700 dark:hover:bg-stone-800"
                            >
                                <i className="fa-solid fa-xmark text-xl" aria-hidden="true" />
                            </button>
                        </div>
                        <div className="grid gap-4 overflow-y-auto px-5 py-4">
                            <div className="flex items-end gap-2">
                                <label className="block flex-1">
                                    <span className="mb-1 block text-sm font-medium text-stone-700 dark:text-stone-200">
                                        {s.tanggal}
                                    </span>
                                    <input
                                        type="date"
                                        value={tanggalPapan}
                                        onChange={(e) => {
                                            setTanggalPapan(e.target.value || tanggalHariIni());
                                            setPendaftaranId('');
                                        }}
                                        onKeyDown={(e) => {
                                            if (e.key === 'Enter') {
                                                e.preventDefault();
                                                void muatPendaftaran(tanggalPapan);
                                            }
                                        }}
                                        className={inputCls}
                                    />
                                </label>
                                <button
                                    type="button"
                                    className={btnSecondary}
                                    onClick={() => void muatPendaftaran(tanggalPapan)}
                                    disabled={memuatPendaftaran}
                                >
                                    {memuatPendaftaran ? s.memuat : s.muatUlang}
                                </button>
                            </div>
                            <label className="block">
                                <span className="mb-1 block text-sm font-medium text-stone-700 dark:text-stone-200">
                                    {s.pendaftaran}
                                </span>
                                <select
                                    value={pendaftaranId}
                                    onChange={(e) => setPendaftaranId(e.target.value)}
                                    required
                                    disabled={memuatPendaftaran || daftarPendaftaran.length === 0}
                                    className={inputCls}
                                >
                                    <option value="">{s.pilih}</option>
                                    {daftarPendaftaran.map((baris) => {
                                        const noRm = baris.pasien?.no_rm ?? baris.nomor_rm;
                                        return (
                                            <option key={baris.id} value={baris.id}>
                                                {`${baris.nomor_register} — ${baris.pasien?.nama ?? '—'}${noRm ? ` (${noRm})` : ''}`}
                                            </option>
                                        );
                                    })}
                                </select>
                                {gagalMuatPendaftaran && !memuatPendaftaran ? (
                                    <span className="mt-1 block text-xs text-stone-500 dark:text-stone-400">
                                        {s.galatMuat}
                                    </span>
                                ) : !memuatPendaftaran && daftarPendaftaran.length === 0 ? (
                                    <span className="mt-1 block text-xs text-stone-500 dark:text-stone-400">
                                        {s.belumAdaData}
                                    </span>
                                ) : null}
                            </label>
                            <label className="block">
                                <span className="mb-1 block text-sm font-medium text-stone-700 dark:text-stone-200">
                                    {s.jenisSurat}
                                </span>
                                <select value={jenis} onChange={(e) => setJenis(e.target.value)} className={inputCls}>
                                    {Object.keys(JENIS_SURAT).map((j) => (
                                        <option key={j} value={j}>
                                            {j}
                                        </option>
                                    ))}
                                </select>
                            </label>
                            {(JENIS_SURAT[jenis] ?? []).map((kolom) => (
                                <label className="block" key={kolom}>
                                    <span className="mb-1 block text-sm font-medium text-stone-700 dark:text-stone-200">
                                        {labelDetail(kolom)}
                                    </span>
                                    <input
                                        type={
                                            kolom === 'tanggal_lahir' || kolom === 'mulai'
                                                ? 'date'
                                                : kolom === 'jumlah_hari'
                                                  ? 'number'
                                                  : 'text'
                                        }
                                        min={kolom === 'jumlah_hari' ? 1 : undefined}
                                        value={detail[kolom] ?? ''}
                                        onChange={(e) => setDetail((lama) => ({ ...lama, [kolom]: e.target.value }))}
                                        className={inputCls}
                                    />
                                </label>
                            ))}
                            {galat ? <p className="text-xs font-medium text-red-700">{galat}</p> : null}
                        </div>
                        <div className="flex items-center justify-end gap-2 border-t border-stone-100 px-5 py-4 dark:border-stone-800">
                            <button type="button" className={btnSecondary} onClick={() => setTerbuka(false)}>
                                {s.batal}
                            </button>
                            <button
                                type="button"
                                className={btnPrimary}
                                onClick={() => void terbitkan()}
                                disabled={mengirim || !pendaftaranId}
                            >
                                {mengirim ? s.menyimpan : s.terbitkanSurat}
                            </button>
                        </div>
                    </div>
                </div>
            ) : null}
            {toast ? (
                <ToastLokal
                    pesan={toast.pesan}
                    jenis="sukses"
                    kunci={toast.kunci}
                    labelTutup={s.tutup}
                    onTutup={() => setToast(null)}
                />
            ) : null}
        </AppLayout>
    );
}
