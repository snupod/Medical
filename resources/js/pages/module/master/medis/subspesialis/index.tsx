import { router, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { kamus } from '../../../../../bahasa';
import {
    btnDanger,
    btnPrimary,
    Field,
    Flash,
    inputCls,
    ModalHapus,
    NomorHalaman,
} from '../../../../../components/Controls';
import AppLayout from '../../../../../layouts/AppLayout';
import type { Paged, SharedProps } from '../../../../../types';

interface BarisSpesialis {
    id: number;
    nama: string;
    kode: string | null;
}

interface BarisSubspesialis {
    id: number;
    nama: string;
    spesialis_id: number | null;
    spesialis: BarisSpesialis | null;
    dokters_count: number;
}

interface DokterPilihan {
    id: number;
    nama: string;
}

interface Props {
    daftar: Paged<BarisSubspesialis>;
    subspesialis: BarisSubspesialis[];
    spesialis: BarisSpesialis[];
    dokters: DokterPilihan[];
}

export default function SubspesialisMapping(props: Props) {
    const page = usePage<SharedProps>();
    const s = kamus[page.props.tampilan.bahasa];
    const bolehUbah = page.props.auth.permissions.includes('master_data.medis');
    const { daftar, subspesialis, dokters } = props;

    const [pasangSub, setPasangSub] = useState('');
    const [pasangDokter, setPasangDokter] = useState('');
    const [utama, setUtama] = useState(false);
    const [galatPasang, setGalatPasang] = useState<Record<string, string>>({});
    const [mengirimPasang, setMengirimPasang] = useState(false);

    const [lepasSub, setLepasSub] = useState('');
    const [lepasDokter, setLepasDokter] = useState('');
    const [galatLepas, setGalatLepas] = useState<Record<string, string>>({});
    const [lepasTerbuka, setLepasTerbuka] = useState(false);

    const pasang = () => {
        if (!pasangSub || !pasangDokter) return;
        setMengirimPasang(true);
        setGalatPasang({});
        router.post(
            '/datamaster/medis/subspesialis-mapping/pasang',
            {
                dokter_id: Number(pasangDokter),
                subspesialis_id: Number(pasangSub),
                utama,
            },
            {
                preserveScroll: true,
                onError: (e) => setGalatPasang(e),
                onFinish: () => setMengirimPasang(false),
            },
        );
    };

    const lepas = () => {
        if (!lepasSub || !lepasDokter) return;
        setGalatLepas({});
        router.delete('/datamaster/medis/subspesialis-mapping/lepas', {
            data: {
                dokter_id: Number(lepasDokter),
                subspesialis_id: Number(lepasSub),
            },
            preserveScroll: true,
            onSuccess: () => setLepasTerbuka(false),
            onError: (e) => {
                setGalatLepas(e);
                setLepasTerbuka(false);
            },
        });
    };

    const pilihanSubspesialis = (nilai: string, onUbah: (v: string) => void, label: string) => (
        <select value={nilai} onChange={(e) => onUbah(e.target.value)} aria-label={label} className={inputCls}>
            <option value="">{s.pilih}</option>
            {subspesialis.map((b) => (
                <option key={b.id} value={b.id}>
                    {b.spesialis ? `${b.nama} — ${b.spesialis.nama}` : b.nama}
                </option>
            ))}
        </select>
    );

    const pilihanDokter = (nilai: string, onUbah: (v: string) => void, label: string) => (
        <select value={nilai} onChange={(e) => onUbah(e.target.value)} aria-label={label} className={inputCls}>
            <option value="">{s.pilih}</option>
            {dokters.map((d) => (
                <option key={d.id} value={d.id}>
                    {d.nama}
                </option>
            ))}
        </select>
    );

    const th = 'px-3 py-3 text-left text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400';

    return (
        <AppLayout>
            <Flash />
            <div className="space-y-4">
                <div>
                    <h1 className="mt-2 text-2xl font-bold">{s.subspesialisMapping}</h1>
                    <p className="mt-1 text-sm text-stone-500">{s.jumlahData.replace('{n}', String(daftar.total))}</p>
                </div>

                {bolehUbah ? (
                    <>
                        <section className="rounded-lg border border-stone-200 bg-white px-4 py-4 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                            <h2 className="text-sm font-semibold">{s.pasangDokter}</h2>
                            <div className="mt-4 grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
                                <Field label={s.subspesialis} error={galatPasang.subspesialis_id}>
                                    {pilihanSubspesialis(pasangSub, setPasangSub, s.subspesialis)}
                                </Field>
                                <Field label={s.dokter} error={galatPasang.dokter_id}>
                                    {pilihanDokter(pasangDokter, setPasangDokter, s.dokter)}
                                </Field>
                                <label className="flex items-center gap-2 self-end pb-2 text-sm font-medium text-stone-700 dark:text-stone-200">
                                    <input
                                        type="checkbox"
                                        checked={utama}
                                        onChange={(e) => setUtama(e.target.checked)}
                                        className="size-4 accent-teal-700"
                                    />
                                    {s.utamaLabel}
                                </label>
                            </div>
                            <div className="mt-4 flex items-center justify-end">
                                <button
                                    type="button"
                                    className={btnPrimary}
                                    onClick={pasang}
                                    disabled={mengirimPasang || !pasangSub || !pasangDokter}
                                >
                                    {mengirimPasang ? s.menyimpan : s.pasangDokter}
                                </button>
                            </div>
                        </section>

                        <section className="rounded-lg border border-stone-200 bg-white px-4 py-4 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                            <h2 className="text-sm font-semibold">{s.lepasDokter}</h2>
                            <div className="mt-4 grid gap-4 sm:grid-cols-2">
                                <Field label={s.subspesialis} error={galatLepas.subspesialis_id}>
                                    {pilihanSubspesialis(lepasSub, setLepasSub, s.subspesialis)}
                                </Field>
                                <Field label={s.dokter} error={galatLepas.dokter_id}>
                                    {pilihanDokter(lepasDokter, setLepasDokter, s.dokter)}
                                </Field>
                            </div>
                            <div className="mt-4 flex items-center justify-end">
                                <button
                                    type="button"
                                    className={btnDanger}
                                    onClick={() => setLepasTerbuka(true)}
                                    disabled={!lepasSub || !lepasDokter}
                                >
                                    {s.lepasDokter}
                                </button>
                            </div>
                        </section>
                    </>
                ) : null}

                <section className="overflow-hidden rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
                    <table className="w-full table-fixed text-left text-sm">
                        <colgroup>
                            <col className="w-[40%]" />
                            <col className="w-[35%]" />
                            <col />
                        </colgroup>
                        <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                            <tr>
                                <th className={th}>{s.subspesialis}</th>
                                <th className={th}>{s.spesialisLabel}</th>
                                <th className={th}>{s.dokterTerpasang}</th>
                            </tr>
                        </thead>
                        <tbody className="[&>tr:nth-child(even)]:bg-stone-50/60 dark:[&>tr:nth-child(even)]:bg-stone-800/40">
                            {daftar.data.map((b) => (
                                <tr
                                    key={b.id}
                                    className="border-b border-stone-100 last:border-0 hover:bg-stone-100/80 dark:border-stone-800 dark:hover:bg-stone-800/70"
                                >
                                    <td className="px-3 py-3 break-words">{b.nama}</td>
                                    <td className="px-3 py-3 break-words">{b.spesialis?.nama ?? '—'}</td>
                                    <td className="px-3 py-3">{b.dokters_count}</td>
                                </tr>
                            ))}
                            {daftar.data.length === 0 ? (
                                <tr>
                                    <td colSpan={3} className="px-4 py-10 text-center text-stone-500">
                                        {s.belumAdaData}
                                    </td>
                                </tr>
                            ) : null}
                        </tbody>
                    </table>
                    <div className="flex flex-wrap items-center justify-between gap-2 border-t border-stone-200 px-4 py-3 text-sm text-stone-600 dark:border-stone-800 dark:text-stone-300">
                        <span>
                            {s.halamanDari
                                .replace('{a}', String(daftar.current_page))
                                .replace('{b}', String(daftar.last_page))
                                .replace('{n}', String(daftar.total))}
                        </span>
                        <NomorHalaman
                            aktif={daftar.current_page}
                            total={daftar.last_page}
                            onPilih={(n) =>
                                router.visit(`/datamaster/medis/subspesialis-mapping?page=${n}`, {
                                    preserveScroll: true,
                                })
                            }
                        />
                    </div>
                </section>
            </div>

            <ModalHapus
                terbuka={lepasTerbuka}
                judul={s.lepasDokter}
                keterangan={s.lepasPasanganKeterangan}
                labelBatal={s.batal}
                labelHapus={s.lepas}
                onBatal={() => setLepasTerbuka(false)}
                onYa={lepas}
            />
        </AppLayout>
    );
}
