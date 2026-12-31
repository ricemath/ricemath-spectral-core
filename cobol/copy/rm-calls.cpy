*> From capi/include/ricemath_spectral_core.h. See cobol/generate.py.
rm-dft-direct.
    call static "rm_spectralcore_dft_direct" using
        by value rm-x
        by value rm-x-len
        by value rm-direction
        by value rm-norm
        by value rm-out
        by value rm-out-len
        by value rm-detail
        returning rm-status
    end-call.
rm-dft-direct-f32.
    call static "rm_spectralcore_dft_direct_f32" using
        by value rm-x
        by value rm-x-len
        by value rm-direction
        by value rm-norm
        by value rm-out
        by value rm-out-len
        by value rm-detail
        returning rm-status
    end-call.
rm-dft-direct-u.
    call static "rm_spectralcore_dft_direct_u" using
        by value rm-x
        by value rm-x-len
        by value rm-std-dev
        by value rm-std-dev-len
        by value rm-direction
        by value rm-norm
        by value rm-out
        by value rm-out-len
        by value rm-variance
        by value rm-variance-len
        by value rm-detail
        returning rm-status
    end-call.
rm-dft-direct-u-f32.
    call static "rm_spectralcore_dft_direct_u_f32" using
        by value rm-x
        by value rm-x-len
        by value rm-std-dev
        by value rm-std-dev-len
        by value rm-direction
        by value rm-norm
        by value rm-out
        by value rm-out-len
        by value rm-variance
        by value rm-variance-len
        by value rm-detail
        returning rm-status
    end-call.
rm-fft.
    call static "rm_spectralcore_fft" using
        by value rm-x
        by value rm-x-len
        by value rm-direction
        by value rm-norm
        by value rm-out
        by value rm-out-len
        by value rm-scratch
        by value rm-scratch-len
        by value rm-detail
        returning rm-status
    end-call.
rm-fft-f32.
    call static "rm_spectralcore_fft_f32" using
        by value rm-x
        by value rm-x-len
        by value rm-direction
        by value rm-norm
        by value rm-out
        by value rm-out-len
        by value rm-scratch
        by value rm-scratch-len
        by value rm-detail
        returning rm-status
    end-call.
rm-fft-u.
    call static "rm_spectralcore_fft_u" using
        by value rm-x
        by value rm-x-len
        by value rm-std-dev
        by value rm-std-dev-len
        by value rm-direction
        by value rm-norm
        by value rm-out
        by value rm-out-len
        by value rm-variance
        by value rm-variance-len
        by value rm-scratch
        by value rm-scratch-len
        by value rm-detail
        returning rm-status
    end-call.
rm-fft-u-f32.
    call static "rm_spectralcore_fft_u_f32" using
        by value rm-x
        by value rm-x-len
        by value rm-std-dev
        by value rm-std-dev-len
        by value rm-direction
        by value rm-norm
        by value rm-out
        by value rm-out-len
        by value rm-variance
        by value rm-variance-len
        by value rm-scratch
        by value rm-scratch-len
        by value rm-detail
        returning rm-status
    end-call.
rm-rfft.
    call static "rm_spectralcore_rfft" using
        by value rm-x
        by value rm-x-len
        by value rm-norm
        by value rm-out
        by value rm-out-len
        by value rm-scratch
        by value rm-scratch-len
        by value rm-detail
        returning rm-status
    end-call.
rm-rfft-f32.
    call static "rm_spectralcore_rfft_f32" using
        by value rm-x
        by value rm-x-len
        by value rm-norm
        by value rm-out
        by value rm-out-len
        by value rm-scratch
        by value rm-scratch-len
        by value rm-detail
        returning rm-status
    end-call.
rm-rfft-u.
    call static "rm_spectralcore_rfft_u" using
        by value rm-x
        by value rm-x-len
        by value rm-std-dev
        by value rm-std-dev-len
        by value rm-norm
        by value rm-out
        by value rm-out-len
        by value rm-variance
        by value rm-variance-len
        by value rm-scratch
        by value rm-scratch-len
        by value rm-detail
        returning rm-status
    end-call.
rm-rfft-u-f32.
    call static "rm_spectralcore_rfft_u_f32" using
        by value rm-x
        by value rm-x-len
        by value rm-std-dev
        by value rm-std-dev-len
        by value rm-norm
        by value rm-out
        by value rm-out-len
        by value rm-variance
        by value rm-variance-len
        by value rm-scratch
        by value rm-scratch-len
        by value rm-detail
        returning rm-status
    end-call.
rm-irfft.
    call static "rm_spectralcore_irfft" using
        by value rm-x
        by value rm-x-len
        by value rm-norm
        by value rm-out
        by value rm-out-len
        by value rm-scratch
        by value rm-scratch-len
        by value rm-detail
        returning rm-status
    end-call.
rm-irfft-f32.
    call static "rm_spectralcore_irfft_f32" using
        by value rm-x
        by value rm-x-len
        by value rm-norm
        by value rm-out
        by value rm-out-len
        by value rm-scratch
        by value rm-scratch-len
        by value rm-detail
        returning rm-status
    end-call.
rm-irfft-u.
    call static "rm_spectralcore_irfft_u" using
        by value rm-x
        by value rm-x-len
        by value rm-std-dev
        by value rm-std-dev-len
        by value rm-norm
        by value rm-out
        by value rm-out-len
        by value rm-out-std-dev
        by value rm-out-std-dev-len
        by value rm-scratch
        by value rm-scratch-len
        by value rm-detail
        returning rm-status
    end-call.
rm-irfft-u-f32.
    call static "rm_spectralcore_irfft_u_f32" using
        by value rm-x
        by value rm-x-len
        by value rm-std-dev
        by value rm-std-dev-len
        by value rm-norm
        by value rm-out
        by value rm-out-len
        by value rm-out-std-dev
        by value rm-out-std-dev-len
        by value rm-scratch
        by value rm-scratch-len
        by value rm-detail
        returning rm-status
    end-call.
rm-real-transform.
    call static "rm_spectralcore_real_transform" using
        by value rm-x
        by value rm-x-len
        by value rm-kind
        by value rm-norm
        by value rm-out
        by value rm-out-len
        by value rm-scratch
        by value rm-scratch-len
        by value rm-detail
        returning rm-status
    end-call.
rm-real-transform-f32.
    call static "rm_spectralcore_real_transform_f32" using
        by value rm-x
        by value rm-x-len
        by value rm-kind
        by value rm-norm
        by value rm-out
        by value rm-out-len
        by value rm-scratch
        by value rm-scratch-len
        by value rm-detail
        returning rm-status
    end-call.
rm-inverse-real-transform.
    call static "rm_spectralcore_inverse_real_transform" using
        by value rm-x
        by value rm-x-len
        by value rm-kind
        by value rm-norm
        by value rm-out
        by value rm-out-len
        by value rm-scratch
        by value rm-scratch-len
        by value rm-detail
        returning rm-status
    end-call.
rm-inverse-real-transform-f32.
    call static "rm_spectralcore_inverse_real_transform_f32" using
        by value rm-x
        by value rm-x-len
        by value rm-kind
        by value rm-norm
        by value rm-out
        by value rm-out-len
        by value rm-scratch
        by value rm-scratch-len
        by value rm-detail
        returning rm-status
    end-call.
rm-real-transform-u.
    call static "rm_spectralcore_real_transform_u" using
        by value rm-x
        by value rm-x-len
        by value rm-std-dev
        by value rm-std-dev-len
        by value rm-kind
        by value rm-norm
        by value rm-out
        by value rm-out-len
        by value rm-out-std-dev
        by value rm-out-std-dev-len
        by value rm-scratch
        by value rm-scratch-len
        by value rm-detail
        returning rm-status
    end-call.
rm-real-transform-u-f32.
    call static "rm_spectralcore_real_transform_u_f32" using
        by value rm-x
        by value rm-x-len
        by value rm-std-dev
        by value rm-std-dev-len
        by value rm-kind
        by value rm-norm
        by value rm-out
        by value rm-out-len
        by value rm-out-std-dev
        by value rm-out-std-dev-len
        by value rm-scratch
        by value rm-scratch-len
        by value rm-detail
        returning rm-status
    end-call.
rm-fftn.
    call static "rm_spectralcore_fftn" using
        by value rm-x
        by value rm-x-len
        by value rm-shape
        by value rm-ndim
        by value rm-axes
        by value rm-axes-len
        by value rm-direction
        by value rm-norm
        by value rm-out
        by value rm-out-len
        by value rm-scratch
        by value rm-scratch-len
        by value rm-detail
        returning rm-status
    end-call.
rm-fftn-f32.
    call static "rm_spectralcore_fftn_f32" using
        by value rm-x
        by value rm-x-len
        by value rm-shape
        by value rm-ndim
        by value rm-axes
        by value rm-axes-len
        by value rm-direction
        by value rm-norm
        by value rm-out
        by value rm-out-len
        by value rm-scratch
        by value rm-scratch-len
        by value rm-detail
        returning rm-status
    end-call.
rm-fftn-u.
    call static "rm_spectralcore_fftn_u" using
        by value rm-x
        by value rm-x-len
        by value rm-std-dev
        by value rm-std-dev-len
        by value rm-shape
        by value rm-ndim
        by value rm-axes
        by value rm-axes-len
        by value rm-direction
        by value rm-norm
        by value rm-out
        by value rm-out-len
        by value rm-variance
        by value rm-variance-len
        by value rm-scratch
        by value rm-scratch-len
        by value rm-detail
        returning rm-status
    end-call.
rm-fftn-u-f32.
    call static "rm_spectralcore_fftn_u_f32" using
        by value rm-x
        by value rm-x-len
        by value rm-std-dev
        by value rm-std-dev-len
        by value rm-shape
        by value rm-ndim
        by value rm-axes
        by value rm-axes-len
        by value rm-direction
        by value rm-norm
        by value rm-out
        by value rm-out-len
        by value rm-variance
        by value rm-variance-len
        by value rm-scratch
        by value rm-scratch-len
        by value rm-detail
        returning rm-status
    end-call.
rm-rfftn.
    call static "rm_spectralcore_rfftn" using
        by value rm-x
        by value rm-x-len
        by value rm-shape
        by value rm-ndim
        by value rm-axes
        by value rm-axes-len
        by value rm-norm
        by value rm-out
        by value rm-out-len
        by value rm-scratch
        by value rm-scratch-len
        by value rm-detail
        returning rm-status
    end-call.
rm-rfftn-f32.
    call static "rm_spectralcore_rfftn_f32" using
        by value rm-x
        by value rm-x-len
        by value rm-shape
        by value rm-ndim
        by value rm-axes
        by value rm-axes-len
        by value rm-norm
        by value rm-out
        by value rm-out-len
        by value rm-scratch
        by value rm-scratch-len
        by value rm-detail
        returning rm-status
    end-call.
rm-rfftn-u.
    call static "rm_spectralcore_rfftn_u" using
        by value rm-x
        by value rm-x-len
        by value rm-std-dev
        by value rm-std-dev-len
        by value rm-shape
        by value rm-ndim
        by value rm-axes
        by value rm-axes-len
        by value rm-norm
        by value rm-out
        by value rm-out-len
        by value rm-variance
        by value rm-variance-len
        by value rm-scratch
        by value rm-scratch-len
        by value rm-detail
        returning rm-status
    end-call.
rm-rfftn-u-f32.
    call static "rm_spectralcore_rfftn_u_f32" using
        by value rm-x
        by value rm-x-len
        by value rm-std-dev
        by value rm-std-dev-len
        by value rm-shape
        by value rm-ndim
        by value rm-axes
        by value rm-axes-len
        by value rm-norm
        by value rm-out
        by value rm-out-len
        by value rm-variance
        by value rm-variance-len
        by value rm-scratch
        by value rm-scratch-len
        by value rm-detail
        returning rm-status
    end-call.
rm-irfftn.
    call static "rm_spectralcore_irfftn" using
        by value rm-x
        by value rm-x-len
        by value rm-shape
        by value rm-ndim
        by value rm-axes
        by value rm-axes-len
        by value rm-norm
        by value rm-out
        by value rm-out-len
        by value rm-scratch
        by value rm-scratch-len
        by value rm-detail
        returning rm-status
    end-call.
rm-irfftn-f32.
    call static "rm_spectralcore_irfftn_f32" using
        by value rm-x
        by value rm-x-len
        by value rm-shape
        by value rm-ndim
        by value rm-axes
        by value rm-axes-len
        by value rm-norm
        by value rm-out
        by value rm-out-len
        by value rm-scratch
        by value rm-scratch-len
        by value rm-detail
        returning rm-status
    end-call.
rm-irfftn-u.
    call static "rm_spectralcore_irfftn_u" using
        by value rm-x
        by value rm-x-len
        by value rm-std-dev
        by value rm-std-dev-len
        by value rm-shape
        by value rm-ndim
        by value rm-axes
        by value rm-axes-len
        by value rm-norm
        by value rm-out
        by value rm-out-len
        by value rm-out-std-dev
        by value rm-out-std-dev-len
        by value rm-scratch
        by value rm-scratch-len
        by value rm-detail
        returning rm-status
    end-call.
rm-irfftn-u-f32.
    call static "rm_spectralcore_irfftn_u_f32" using
        by value rm-x
        by value rm-x-len
        by value rm-std-dev
        by value rm-std-dev-len
        by value rm-shape
        by value rm-ndim
        by value rm-axes
        by value rm-axes-len
        by value rm-norm
        by value rm-out
        by value rm-out-len
        by value rm-out-std-dev
        by value rm-out-std-dev-len
        by value rm-scratch
        by value rm-scratch-len
        by value rm-detail
        returning rm-status
    end-call.
rm-hartley.
    call static "rm_spectralcore_hartley" using
        by value rm-x
        by value rm-x-len
        by value rm-norm
        by value rm-out
        by value rm-out-len
        by value rm-detail
        returning rm-status
    end-call.
rm-hartley-f32.
    call static "rm_spectralcore_hartley_f32" using
        by value rm-x
        by value rm-x-len
        by value rm-norm
        by value rm-out
        by value rm-out-len
        by value rm-detail
        returning rm-status
    end-call.
rm-inverse-hartley.
    call static "rm_spectralcore_inverse_hartley" using
        by value rm-x
        by value rm-x-len
        by value rm-norm
        by value rm-out
        by value rm-out-len
        by value rm-detail
        returning rm-status
    end-call.
rm-inverse-hartley-f32.
    call static "rm_spectralcore_inverse_hartley_f32" using
        by value rm-x
        by value rm-x-len
        by value rm-norm
        by value rm-out
        by value rm-out-len
        by value rm-detail
        returning rm-status
    end-call.
rm-hartley-u.
    call static "rm_spectralcore_hartley_u" using
        by value rm-x
        by value rm-x-len
        by value rm-std-dev
        by value rm-std-dev-len
        by value rm-norm
        by value rm-out
        by value rm-out-len
        by value rm-out-std-dev
        by value rm-out-std-dev-len
        by value rm-detail
        returning rm-status
    end-call.
rm-hartley-u-f32.
    call static "rm_spectralcore_hartley_u_f32" using
        by value rm-x
        by value rm-x-len
        by value rm-std-dev
        by value rm-std-dev-len
        by value rm-norm
        by value rm-out
        by value rm-out-len
        by value rm-out-std-dev
        by value rm-out-std-dev-len
        by value rm-detail
        returning rm-status
    end-call.
rm-mdct.
    call static "rm_spectralcore_mdct" using
        by value rm-x
        by value rm-x-len
        by value rm-window
        by value rm-window-len
        by value rm-out
        by value rm-out-len
        by value rm-detail
        returning rm-status
    end-call.
rm-mdct-f32.
    call static "rm_spectralcore_mdct_f32" using
        by value rm-x
        by value rm-x-len
        by value rm-window
        by value rm-window-len
        by value rm-out
        by value rm-out-len
        by value rm-detail
        returning rm-status
    end-call.
rm-imdct.
    call static "rm_spectralcore_imdct" using
        by value rm-x
        by value rm-x-len
        by value rm-window
        by value rm-window-len
        by value rm-out
        by value rm-out-len
        by value rm-detail
        returning rm-status
    end-call.
rm-imdct-f32.
    call static "rm_spectralcore_imdct_f32" using
        by value rm-x
        by value rm-x-len
        by value rm-window
        by value rm-window-len
        by value rm-out
        by value rm-out-len
        by value rm-detail
        returning rm-status
    end-call.
rm-walsh-hadamard.
    call static "rm_spectralcore_walsh_hadamard" using
        by value rm-x
        by value rm-x-len
        by value rm-order
        by value rm-norm
        by value rm-out
        by value rm-out-len
        by value rm-detail
        returning rm-status
    end-call.
rm-walsh-hadamard-f32.
    call static "rm_spectralcore_walsh_hadamard_f32" using
        by value rm-x
        by value rm-x-len
        by value rm-order
        by value rm-norm
        by value rm-out
        by value rm-out-len
        by value rm-detail
        returning rm-status
    end-call.
rm-inverse-walsh-hadamard.
    call static "rm_spectralcore_inverse_walsh_hadamard" using
        by value rm-x
        by value rm-x-len
        by value rm-order
        by value rm-norm
        by value rm-out
        by value rm-out-len
        by value rm-detail
        returning rm-status
    end-call.
rm-inverse-walsh-hadamard-f32.
    call static "rm_spectralcore_inverse_walsh_hadamard_f32" using
        by value rm-x
        by value rm-x-len
        by value rm-order
        by value rm-norm
        by value rm-out
        by value rm-out-len
        by value rm-detail
        returning rm-status
    end-call.
rm-fftfreq.
    call static "rm_spectralcore_fftfreq" using
        by value rm-spacing
        by value rm-out
        by value rm-out-len
        by value rm-detail
        returning rm-status
    end-call.
rm-fftfreq-f32.
    call static "rm_spectralcore_fftfreq_f32" using
        by value rm-spacing32
        by value rm-out
        by value rm-out-len
        by value rm-detail
        returning rm-status
    end-call.
rm-rfftfreq.
    call static "rm_spectralcore_rfftfreq" using
        by value rm-n
        by value rm-spacing
        by value rm-out
        by value rm-out-len
        by value rm-detail
        returning rm-status
    end-call.
rm-rfftfreq-f32.
    call static "rm_spectralcore_rfftfreq_f32" using
        by value rm-n
        by value rm-spacing32
        by value rm-out
        by value rm-out-len
        by value rm-detail
        returning rm-status
    end-call.
rm-fftshift.
    call static "rm_spectralcore_fftshift" using
        by value rm-x
        by value rm-x-len
        by value rm-shape
        by value rm-ndim
        by value rm-axes
        by value rm-axes-len
        by value rm-detail
        returning rm-status
    end-call.
rm-fftshift-f32.
    call static "rm_spectralcore_fftshift_f32" using
        by value rm-x
        by value rm-x-len
        by value rm-shape
        by value rm-ndim
        by value rm-axes
        by value rm-axes-len
        by value rm-detail
        returning rm-status
    end-call.
rm-ifftshift.
    call static "rm_spectralcore_ifftshift" using
        by value rm-x
        by value rm-x-len
        by value rm-shape
        by value rm-ndim
        by value rm-axes
        by value rm-axes-len
        by value rm-detail
        returning rm-status
    end-call.
rm-ifftshift-f32.
    call static "rm_spectralcore_ifftshift_f32" using
        by value rm-x
        by value rm-x-len
        by value rm-shape
        by value rm-ndim
        by value rm-axes
        by value rm-axes-len
        by value rm-detail
        returning rm-status
    end-call.
rm-transform-axes.
    call static "rm_spectralcore_transform_axes" using
        by value rm-x
        by value rm-x-len
        by value rm-shape
        by value rm-ndim
        by value rm-kinds
        by value rm-kinds-len
        by value rm-norm
        by value rm-out
        by value rm-out-len
        by value rm-scratch
        by value rm-scratch-len
        by value rm-detail
        returning rm-status
    end-call.
rm-transform-axes-f32.
    call static "rm_spectralcore_transform_axes_f32" using
        by value rm-x
        by value rm-x-len
        by value rm-shape
        by value rm-ndim
        by value rm-kinds
        by value rm-kinds-len
        by value rm-norm
        by value rm-out
        by value rm-out-len
        by value rm-scratch
        by value rm-scratch-len
        by value rm-detail
        returning rm-status
    end-call.
rm-transform-axes-u.
    call static "rm_spectralcore_transform_axes_u" using
        by value rm-x
        by value rm-x-len
        by value rm-std-dev
        by value rm-std-dev-len
        by value rm-shape
        by value rm-ndim
        by value rm-kinds
        by value rm-kinds-len
        by value rm-norm
        by value rm-out
        by value rm-out-len
        by value rm-variance
        by value rm-variance-len
        by value rm-scratch
        by value rm-scratch-len
        by value rm-detail
        returning rm-status
    end-call.
rm-transform-axes-u-f32.
    call static "rm_spectralcore_transform_axes_u_f32" using
        by value rm-x
        by value rm-x-len
        by value rm-std-dev
        by value rm-std-dev-len
        by value rm-shape
        by value rm-ndim
        by value rm-kinds
        by value rm-kinds-len
        by value rm-norm
        by value rm-out
        by value rm-out-len
        by value rm-variance
        by value rm-variance-len
        by value rm-scratch
        by value rm-scratch-len
        by value rm-detail
        returning rm-status
    end-call.
rm-fft-batch.
    call static "rm_spectralcore_fft_batch" using
        by value rm-x
        by value rm-x-len
        by value rm-offsets
        by value rm-offsets-len
        by value rm-direction
        by value rm-norm
        by value rm-out
        by value rm-out-len
        by value rm-scratch
        by value rm-scratch-len
        by value rm-detail
        returning rm-status
    end-call.
rm-fft-batch-f32.
    call static "rm_spectralcore_fft_batch_f32" using
        by value rm-x
        by value rm-x-len
        by value rm-offsets
        by value rm-offsets-len
        by value rm-direction
        by value rm-norm
        by value rm-out
        by value rm-out-len
        by value rm-scratch
        by value rm-scratch-len
        by value rm-detail
        returning rm-status
    end-call.
rm-fft-batch-u.
    call static "rm_spectralcore_fft_batch_u" using
        by value rm-x
        by value rm-x-len
        by value rm-std-dev
        by value rm-std-dev-len
        by value rm-offsets
        by value rm-offsets-len
        by value rm-direction
        by value rm-norm
        by value rm-out
        by value rm-out-len
        by value rm-variance
        by value rm-variance-len
        by value rm-scratch
        by value rm-scratch-len
        by value rm-detail
        returning rm-status
    end-call.
rm-fft-batch-u-f32.
    call static "rm_spectralcore_fft_batch_u_f32" using
        by value rm-x
        by value rm-x-len
        by value rm-std-dev
        by value rm-std-dev-len
        by value rm-offsets
        by value rm-offsets-len
        by value rm-direction
        by value rm-norm
        by value rm-out
        by value rm-out-len
        by value rm-variance
        by value rm-variance-len
        by value rm-scratch
        by value rm-scratch-len
        by value rm-detail
        returning rm-status
    end-call.
rm-fft-scratch-len.
    call static "rm_spectralcore_fft_scratch_len" using
        by value rm-n
        returning rm-size-result
    end-call.
rm-real-scratch-len.
    call static "rm_spectralcore_real_scratch_len" using
        by value rm-n
        by value rm-kind
        returning rm-size-result
    end-call.
rm-fftn-scratch-len.
    call static "rm_spectralcore_fftn_scratch_len" using
        by value rm-shape
        by value rm-ndim
        by value rm-axes
        by value rm-axes-len
        returning rm-size-result
    end-call.
rm-rfftn-scratch-len.
    call static "rm_spectralcore_rfftn_scratch_len" using
        by value rm-shape
        by value rm-ndim
        by value rm-axes
        by value rm-axes-len
        returning rm-size-result
    end-call.
rm-irfftn-scratch-len.
    call static "rm_spectralcore_irfftn_scratch_len" using
        by value rm-shape
        by value rm-ndim
        by value rm-axes
        by value rm-axes-len
        returning rm-size-result
    end-call.
rm-transform-axes-scratch-len.
    call static "rm_spectralcore_transform_axes_scratch_len" using
        by value rm-shape
        by value rm-ndim
        by value rm-kinds
        by value rm-kinds-len
        returning rm-size-result
    end-call.
rm-fft-batch-scratch-len.
    call static "rm_spectralcore_fft_batch_scratch_len" using
        by value rm-offsets
        by value rm-offsets-len
        returning rm-size-result
    end-call.
rm-next-fast-len.
    call static "rm_spectralcore_next_fast_len" using
        by value rm-n
        by value rm-out
        by value rm-detail
        returning rm-status
    end-call.
rm-rfft-ratio.
    call static "rm_spectralcore_rfft_ratio" using
        by value rm-x
        by value rm-x-len
        by value rm-norm
        by value rm-out
        by value rm-out-len
        by value rm-scratch
        by value rm-scratch-len
        by value rm-work
        by value rm-work-len
        by value rm-detail
        returning rm-status
    end-call.
rm-rfft-i64.
    call static "rm_spectralcore_rfft_i64" using
        by value rm-x
        by value rm-x-len
        by value rm-norm
        by value rm-out
        by value rm-out-len
        by value rm-scratch
        by value rm-scratch-len
        by value rm-work
        by value rm-work-len
        by value rm-detail
        returning rm-status
    end-call.
rm-rfftn-ratio.
    call static "rm_spectralcore_rfftn_ratio" using
        by value rm-x
        by value rm-x-len
        by value rm-shape
        by value rm-ndim
        by value rm-axes
        by value rm-axes-len
        by value rm-norm
        by value rm-out
        by value rm-out-len
        by value rm-scratch
        by value rm-scratch-len
        by value rm-work
        by value rm-work-len
        by value rm-detail
        returning rm-status
    end-call.
rm-rfftn-i64.
    call static "rm_spectralcore_rfftn_i64" using
        by value rm-x
        by value rm-x-len
        by value rm-shape
        by value rm-ndim
        by value rm-axes
        by value rm-axes-len
        by value rm-norm
        by value rm-out
        by value rm-out-len
        by value rm-scratch
        by value rm-scratch-len
        by value rm-work
        by value rm-work-len
        by value rm-detail
        returning rm-status
    end-call.
