import { usePage } from '@inertiajs/react';

import { kamus } from '../../../../bahasa';
import {
    HalamanPegawai,
    type BarisPegawai,
    type KartuStatistikData,
    type PilihanPegawai,
} from '../../../../components/Pegawai';
import { Flash } from '../../../../components/Controls';
import AppLayout from '../../../../layouts/AppLayout';
import type { Paged, SharedProps } from '../../../../types';

interface Props extends PilihanPegawai {
    staffs: Paged<BarisPegawai>;
    totalStaff: number;
    staffBulanIni: number;
}

export default function Staff(props: Props) {
    const page = usePage<SharedProps>();
    const s = kamus[page.props.tampilan.bahasa];
    const { staffs, posker, provinsi, kelamin, goldar, pernikahan, agama, pendidikan, suku, bangsa, bahasa } = props;

    const kartu: KartuStatistikData[] = [
        {
            label: s.totalStaff,
            nilai: props.totalStaff,
            ikon: 'fa-solid fa-users',
            wadahIkon: 'bg-teal-50 text-teal-700 dark:bg-teal-900/40 dark:text-teal-200',
        },
        {
            label: s.staffBaruBulanIni,
            nilai: props.staffBulanIni,
            ikon: 'fa-solid fa-user-plus',
            wadahIkon: 'bg-blue-50 text-blue-700 dark:bg-blue-900/40 dark:text-blue-200',
        },
    ];

    return (
        <AppLayout>
            <Flash />
            <HalamanPegawai
                jenis="staff"
                endpoint="/sdm/staff"
                judul={s.staff}
                data={staffs}
                pilihan={{ posker, provinsi, kelamin, goldar, pernikahan, agama, pendidikan, suku, bangsa, bahasa }}
                kartu={kartu}
                bolehUbah={page.props.auth.permissions.includes('sdm.staff')}
            />
        </AppLayout>
    );
}
