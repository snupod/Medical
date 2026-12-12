import { Form, usePage } from '@inertiajs/react';

import { kamus } from '../../bahasa';

import AuthShell, { authBtnCls, KolomSandi } from '../../components/AuthShell';
import type { SharedProps } from '../../types';
import { Flash } from '../../components/Controls';

export default function ConfirmPassword() {
    const bahasa = usePage<SharedProps>().props.tampilan.bahasa;
    const s = kamus[bahasa];
    return (
        <AuthShell>
            <h2 className="text-center text-lg font-semibold text-stone-800">{s.konfirmasiJudul}</h2>
            <p className="mt-2 text-center text-sm text-stone-500">{s.konfirmasiKeterangan}</p>

            <div className="mt-5">
                <Flash />
            </div>

            <Form action="/confirm-password" method="post" className="mt-5 space-y-4">
                {({ errors, processing }) => (
                    <>
                        <KolomSandi
                            id="password"
                            label={s.kataSandi}
                            error={errors.password}
                            autoComplete="current-password"
                            autoFocus
                            bahasa={bahasa}
                        />
                        <button type="submit" className={authBtnCls} disabled={processing}>
                            {processing ? s.memproses : s.konfirmasiBtn}
                        </button>
                    </>
                )}
            </Form>
        </AuthShell>
    );
}
