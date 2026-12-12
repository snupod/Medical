import { Form, useForm, usePage } from '@inertiajs/react';

import { kamus } from '../../bahasa';

import AuthShell, { authBtnCls } from '../../components/AuthShell';
import type { SharedProps } from '../../types';
import { Flash } from '../../components/Controls';

interface Props {
    email: string;
}

export default function VerifyEmail({ email }: Props) {
    const s = kamus[usePage<SharedProps>().props.tampilan.bahasa];
    const keluar = useForm({});
    return (
        <AuthShell>
            <h2 className="text-center text-lg font-semibold text-stone-800">{s.verifJudul}</h2>
            <p className="mt-2 text-center text-sm text-stone-500">
                {s.verifKeteranganAwal} <span className="font-medium text-stone-700">{email}</span>.{' '}
                {s.verifKeteranganAkhir}
            </p>

            <div className="mt-5">
                <Flash />
            </div>

            <Form action="/email/verification-notification" method="post" className="mt-5">
                {({ processing }) => (
                    <button type="submit" className={authBtnCls} disabled={processing}>
                        {processing ? s.memproses : s.kirimUlangVerif}
                    </button>
                )}
            </Form>

            <p className="mt-5 text-center text-sm">
                <button
                    type="button"
                    className="text-stone-500 hover:text-teal-600 hover:underline"
                    disabled={keluar.processing}
                    onClick={() => keluar.post('/logout')}
                >
                    {s.keluar}
                </button>
            </p>
        </AuthShell>
    );
}
