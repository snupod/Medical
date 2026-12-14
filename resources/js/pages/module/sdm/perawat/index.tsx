import { usePage } from '@inertiajs/react';

import { kamus } from '../../../../bahasa';
import { Flash } from '../../../../components/Controls';
import {
    HalamanPegawai,
    type BarisPegawai,
    type KartuStatistikData,
    type PilihanPegawai,
} from '../../../../components/Pegawai';
import AppLayout from '../../../../layouts/AppLayout';
import type { Paged, SharedProps } from '../../../../types';

interface Props extends PilihanPegawai {
    perawats: Paged<BarisPegawai>;
    totalPerawat: number;
    perawatVerifikasi: number;
    perawatBelumVerifikasi: number;
    perawatBulanIni: number;
}

export default function Perawat(props: Props) {
    const page = usePage<SharedProps>();
    const s = kamus[page.props.tampilan.bahasa];
    const { perawats, posker, provinsi, kelamin, goldar, pernikahan, agama, pendidikan, suku, bangsa, bahasa } = props;

    const kartu: KartuStatistikData[] = [
        {
            label: s.totalPerawat,
            nilai: props.totalPerawat,
            ikon: 'fa-solid fa-user-nurse',
            wadahIkon: 'bg-teal-50 text-teal-700 dark:bg-teal-900/40 dark:text-teal-200',
        },
        {
            label: s.perawatTerverifikasi,
            nilai: props.perawatVerifikasi,
            ikon: 'fa-solid fa-user-check',
            wadahIkon: 'bg-sky-50 text-sky-700 dark:bg-sky-900/40 dark:text-sky-200',
        },
        {
            label: s.perawatBaruBulanIni,
            nilai: props.perawatBulanIni,
            ikon: 'fa-solid fa-user-plus',
            wadahIkon: 'bg-blue-50 text-blue-700 dark:bg-blue-900/40 dark:text-blue-200',
        },
        {
            label: s.perawatBelumVerifikasi,
            nilai: props.perawatBelumVerifikasi,
            ikon: 'fa-solid fa-user-clock',
            wadahIkon: 'bg-amber-50 text-amber-700 dark:bg-amber-900/40 dark:text-amber-200',
        },
    ];

    return (
        <AppLayout>
            <Flash />
            <HalamanPegawai
                jenis="perawat"
                endpoint="/sdm/perawat"
                judul={s.perawat}
                data={perawats}
                pilihan={{ posker, provinsi, kelamin, goldar, pernikahan, agama, pendidikan, suku, bangsa, bahasa }}
                kartu={kartu}
                bolehUbah={page.props.auth.permissions.includes('sdm.perawat')}
            />
        </AppLayout>
    );
}
