! Raw bindings of every function of capi/include/ricemath_spectral_core.h.
! Pointer arguments are passed by reference. Use ricemath_spectral_core for the checked interface.
module ricemath_spectral_core_c
  use, intrinsic :: iso_c_binding
  implicit none
  private
  public :: rm_detail, rm_variance64, rm_variance32, rm_polar64, rm_polar32
  type, bind(C) :: rm_detail
    integer(c_int32_t) :: kind
    character(kind=c_char) :: argument(32)
    character(kind=c_char) :: reason(64)
  end type rm_detail
  type, bind(C) :: rm_variance64
    real(c_double) :: re, im, covariance
  end type rm_variance64
  type, bind(C) :: rm_variance32
    real(c_float) :: re, im, covariance
  end type rm_variance32
  type, bind(C) :: rm_polar64
    real(c_double) :: amplitude, amplitude_std_dev, phase, phase_std_dev
  end type rm_polar64
  type, bind(C) :: rm_polar32
    real(c_float) :: amplitude, amplitude_std_dev, phase, phase_std_dev
  end type rm_polar32
  public :: rm_spectralcore_dft_direct, &
    rm_spectralcore_dft_direct_f32, &
    rm_spectralcore_dft_direct_u, &
    rm_spectralcore_dft_direct_u_f32, &
    rm_spectralcore_fft, &
    rm_spectralcore_fft_f32, &
    rm_spectralcore_fft_u, &
    rm_spectralcore_fft_u_f32, &
    rm_spectralcore_rfft, &
    rm_spectralcore_rfft_f32, &
    rm_spectralcore_rfft_u, &
    rm_spectralcore_rfft_u_f32, &
    rm_spectralcore_irfft, &
    rm_spectralcore_irfft_f32, &
    rm_spectralcore_irfft_u, &
    rm_spectralcore_irfft_u_f32, &
    rm_spectralcore_real_transform, &
    rm_spectralcore_real_transform_f32, &
    rm_spectralcore_inverse_real_transform, &
    rm_spectralcore_inverse_real_transform_f32, &
    rm_spectralcore_real_transform_u, &
    rm_spectralcore_real_transform_u_f32, &
    rm_spectralcore_fftn, &
    rm_spectralcore_fftn_f32, &
    rm_spectralcore_fftn_u, &
    rm_spectralcore_fftn_u_f32, &
    rm_spectralcore_fftfreq, &
    rm_spectralcore_fftfreq_f32, &
    rm_spectralcore_rfftfreq, &
    rm_spectralcore_rfftfreq_f32, &
    rm_spectralcore_fftshift, &
    rm_spectralcore_fftshift_f32, &
    rm_spectralcore_ifftshift, &
    rm_spectralcore_ifftshift_f32, &
    rm_spectralcore_transform_axes, &
    rm_spectralcore_transform_axes_f32, &
    rm_spectralcore_transform_axes_u, &
    rm_spectralcore_transform_axes_u_f32, &
    rm_spectralcore_fft_batch, &
    rm_spectralcore_fft_batch_f32, &
    rm_spectralcore_fft_batch_u, &
    rm_spectralcore_fft_batch_u_f32, &
    rm_spectralcore_polar, &
    rm_spectralcore_polar_f32, &
    rm_spectralcore_fft_scratch_len, &
    rm_spectralcore_real_scratch_len, &
    rm_spectralcore_fftn_scratch_len, &
    rm_spectralcore_transform_axes_scratch_len, &
    rm_spectralcore_fft_batch_scratch_len, &
    rm_spectralcore_next_fast_len, &
    rm_spectralcore_rfftn, &
    rm_spectralcore_rfftn_f32, &
    rm_spectralcore_rfftn_u, &
    rm_spectralcore_rfftn_u_f32, &
    rm_spectralcore_irfftn, &
    rm_spectralcore_irfftn_f32, &
    rm_spectralcore_irfftn_u, &
    rm_spectralcore_irfftn_u_f32, &
    rm_spectralcore_hartley, &
    rm_spectralcore_hartley_f32, &
    rm_spectralcore_inverse_hartley, &
    rm_spectralcore_inverse_hartley_f32, &
    rm_spectralcore_hartley_u, &
    rm_spectralcore_hartley_u_f32, &
    rm_spectralcore_mdct, &
    rm_spectralcore_mdct_f32, &
    rm_spectralcore_imdct, &
    rm_spectralcore_imdct_f32, &
    rm_spectralcore_walsh_hadamard, &
    rm_spectralcore_walsh_hadamard_f32, &
    rm_spectralcore_inverse_walsh_hadamard, &
    rm_spectralcore_inverse_walsh_hadamard_f32, &
    rm_spectralcore_rfftn_scratch_len, &
    rm_spectralcore_irfftn_scratch_len,

  interface
    function rm_spectralcore_dft_direct(x, x_len, direction, norm, out, out_len, detail) bind(C, name="rm_spectralcore_dft_direct")
      import
      integer(c_int32_t) :: rm_spectralcore_dft_direct
      complex(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      integer(c_int32_t), value :: direction
      integer(c_int32_t), value :: norm
      complex(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_detail), intent(inout) :: detail
    end function rm_spectralcore_dft_direct

    function rm_spectralcore_dft_direct_f32(x, x_len, direction, norm, out, out_len, detail) bind(C, name="rm_spectralcore_dft_direct_f32")
      import
      integer(c_int32_t) :: rm_spectralcore_dft_direct_f32
      complex(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      integer(c_int32_t), value :: direction
      integer(c_int32_t), value :: norm
      complex(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_detail), intent(inout) :: detail
    end function rm_spectralcore_dft_direct_f32

    function rm_spectralcore_dft_direct_u(x, x_len, std_dev, std_dev_len, direction, norm, out, out_len, variance, variance_len, detail) bind(C, name="rm_spectralcore_dft_direct_u")
      import
      integer(c_int32_t) :: rm_spectralcore_dft_direct_u
      complex(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      complex(c_double), intent(in) :: std_dev(*)
      integer(c_size_t), value :: std_dev_len
      integer(c_int32_t), value :: direction
      integer(c_int32_t), value :: norm
      complex(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_variance64), intent(inout) :: variance(*)
      integer(c_size_t), value :: variance_len
      type(rm_detail), intent(inout) :: detail
    end function rm_spectralcore_dft_direct_u

    function rm_spectralcore_dft_direct_u_f32(x, x_len, std_dev, std_dev_len, direction, norm, out, out_len, variance, variance_len, detail) bind(C, name="rm_spectralcore_dft_direct_u_f32")
      import
      integer(c_int32_t) :: rm_spectralcore_dft_direct_u_f32
      complex(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      complex(c_float), intent(in) :: std_dev(*)
      integer(c_size_t), value :: std_dev_len
      integer(c_int32_t), value :: direction
      integer(c_int32_t), value :: norm
      complex(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_variance32), intent(inout) :: variance(*)
      integer(c_size_t), value :: variance_len
      type(rm_detail), intent(inout) :: detail
    end function rm_spectralcore_dft_direct_u_f32

    function rm_spectralcore_fft(x, x_len, direction, norm, out, out_len, scratch, scratch_len, detail) bind(C, name="rm_spectralcore_fft")
      import
      integer(c_int32_t) :: rm_spectralcore_fft
      complex(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      integer(c_int32_t), value :: direction
      integer(c_int32_t), value :: norm
      complex(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      complex(c_double), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(rm_detail), intent(inout) :: detail
    end function rm_spectralcore_fft

    function rm_spectralcore_fft_f32(x, x_len, direction, norm, out, out_len, scratch, scratch_len, detail) bind(C, name="rm_spectralcore_fft_f32")
      import
      integer(c_int32_t) :: rm_spectralcore_fft_f32
      complex(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      integer(c_int32_t), value :: direction
      integer(c_int32_t), value :: norm
      complex(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      complex(c_float), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(rm_detail), intent(inout) :: detail
    end function rm_spectralcore_fft_f32

    function rm_spectralcore_fft_u(x, x_len, std_dev, std_dev_len, direction, norm, out, out_len, variance, variance_len, scratch, scratch_len, detail) bind(C, name="rm_spectralcore_fft_u")
      import
      integer(c_int32_t) :: rm_spectralcore_fft_u
      complex(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      complex(c_double), intent(in) :: std_dev(*)
      integer(c_size_t), value :: std_dev_len
      integer(c_int32_t), value :: direction
      integer(c_int32_t), value :: norm
      complex(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_variance64), intent(inout) :: variance(*)
      integer(c_size_t), value :: variance_len
      complex(c_double), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(rm_detail), intent(inout) :: detail
    end function rm_spectralcore_fft_u

    function rm_spectralcore_fft_u_f32(x, x_len, std_dev, std_dev_len, direction, norm, out, out_len, variance, variance_len, scratch, scratch_len, detail) bind(C, name="rm_spectralcore_fft_u_f32")
      import
      integer(c_int32_t) :: rm_spectralcore_fft_u_f32
      complex(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      complex(c_float), intent(in) :: std_dev(*)
      integer(c_size_t), value :: std_dev_len
      integer(c_int32_t), value :: direction
      integer(c_int32_t), value :: norm
      complex(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_variance32), intent(inout) :: variance(*)
      integer(c_size_t), value :: variance_len
      complex(c_float), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(rm_detail), intent(inout) :: detail
    end function rm_spectralcore_fft_u_f32

    function rm_spectralcore_rfft(x, x_len, norm, out, out_len, scratch, scratch_len, detail) bind(C, name="rm_spectralcore_rfft")
      import
      integer(c_int32_t) :: rm_spectralcore_rfft
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      integer(c_int32_t), value :: norm
      complex(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      complex(c_double), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(rm_detail), intent(inout) :: detail
    end function rm_spectralcore_rfft

    function rm_spectralcore_rfft_f32(x, x_len, norm, out, out_len, scratch, scratch_len, detail) bind(C, name="rm_spectralcore_rfft_f32")
      import
      integer(c_int32_t) :: rm_spectralcore_rfft_f32
      real(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      integer(c_int32_t), value :: norm
      complex(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      complex(c_float), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(rm_detail), intent(inout) :: detail
    end function rm_spectralcore_rfft_f32

    function rm_spectralcore_rfft_u(x, x_len, std_dev, std_dev_len, norm, out, out_len, variance, variance_len, scratch, scratch_len, detail) bind(C, name="rm_spectralcore_rfft_u")
      import
      integer(c_int32_t) :: rm_spectralcore_rfft_u
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_double), intent(in) :: std_dev(*)
      integer(c_size_t), value :: std_dev_len
      integer(c_int32_t), value :: norm
      complex(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_variance64), intent(inout) :: variance(*)
      integer(c_size_t), value :: variance_len
      complex(c_double), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(rm_detail), intent(inout) :: detail
    end function rm_spectralcore_rfft_u

    function rm_spectralcore_rfft_u_f32(x, x_len, std_dev, std_dev_len, norm, out, out_len, variance, variance_len, scratch, scratch_len, detail) bind(C, name="rm_spectralcore_rfft_u_f32")
      import
      integer(c_int32_t) :: rm_spectralcore_rfft_u_f32
      real(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_float), intent(in) :: std_dev(*)
      integer(c_size_t), value :: std_dev_len
      integer(c_int32_t), value :: norm
      complex(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_variance32), intent(inout) :: variance(*)
      integer(c_size_t), value :: variance_len
      complex(c_float), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(rm_detail), intent(inout) :: detail
    end function rm_spectralcore_rfft_u_f32

    function rm_spectralcore_irfft(x, x_len, norm, out, out_len, scratch, scratch_len, detail) bind(C, name="rm_spectralcore_irfft")
      import
      integer(c_int32_t) :: rm_spectralcore_irfft
      complex(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      integer(c_int32_t), value :: norm
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      complex(c_double), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(rm_detail), intent(inout) :: detail
    end function rm_spectralcore_irfft

    function rm_spectralcore_irfft_f32(x, x_len, norm, out, out_len, scratch, scratch_len, detail) bind(C, name="rm_spectralcore_irfft_f32")
      import
      integer(c_int32_t) :: rm_spectralcore_irfft_f32
      complex(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      integer(c_int32_t), value :: norm
      real(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      complex(c_float), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(rm_detail), intent(inout) :: detail
    end function rm_spectralcore_irfft_f32

    function rm_spectralcore_irfft_u(x, x_len, std_dev, std_dev_len, norm, out, out_len, out_std_dev, out_std_dev_len, scratch, scratch_len, detail) bind(C, name="rm_spectralcore_irfft_u")
      import
      integer(c_int32_t) :: rm_spectralcore_irfft_u
      complex(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      complex(c_double), intent(in) :: std_dev(*)
      integer(c_size_t), value :: std_dev_len
      integer(c_int32_t), value :: norm
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      real(c_double), intent(inout) :: out_std_dev(*)
      integer(c_size_t), value :: out_std_dev_len
      complex(c_double), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(rm_detail), intent(inout) :: detail
    end function rm_spectralcore_irfft_u

    function rm_spectralcore_irfft_u_f32(x, x_len, std_dev, std_dev_len, norm, out, out_len, out_std_dev, out_std_dev_len, scratch, scratch_len, detail) bind(C, name="rm_spectralcore_irfft_u_f32")
      import
      integer(c_int32_t) :: rm_spectralcore_irfft_u_f32
      complex(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      complex(c_float), intent(in) :: std_dev(*)
      integer(c_size_t), value :: std_dev_len
      integer(c_int32_t), value :: norm
      real(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      real(c_float), intent(inout) :: out_std_dev(*)
      integer(c_size_t), value :: out_std_dev_len
      complex(c_float), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(rm_detail), intent(inout) :: detail
    end function rm_spectralcore_irfft_u_f32

    function rm_spectralcore_real_transform(x, x_len, kind, norm, out, out_len, scratch, scratch_len, detail) bind(C, name="rm_spectralcore_real_transform")
      import
      integer(c_int32_t) :: rm_spectralcore_real_transform
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      integer(c_int32_t), value :: kind
      integer(c_int32_t), value :: norm
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      complex(c_double), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(rm_detail), intent(inout) :: detail
    end function rm_spectralcore_real_transform

    function rm_spectralcore_real_transform_f32(x, x_len, kind, norm, out, out_len, scratch, scratch_len, detail) bind(C, name="rm_spectralcore_real_transform_f32")
      import
      integer(c_int32_t) :: rm_spectralcore_real_transform_f32
      real(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      integer(c_int32_t), value :: kind
      integer(c_int32_t), value :: norm
      real(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      complex(c_float), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(rm_detail), intent(inout) :: detail
    end function rm_spectralcore_real_transform_f32

    function rm_spectralcore_inverse_real_transform(x, x_len, kind, norm, out, out_len, scratch, scratch_len, detail) bind(C, name="rm_spectralcore_inverse_real_transform")
      import
      integer(c_int32_t) :: rm_spectralcore_inverse_real_transform
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      integer(c_int32_t), value :: kind
      integer(c_int32_t), value :: norm
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      complex(c_double), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(rm_detail), intent(inout) :: detail
    end function rm_spectralcore_inverse_real_transform

    function rm_spectralcore_inverse_real_transform_f32(x, x_len, kind, norm, out, out_len, scratch, scratch_len, detail) bind(C, name="rm_spectralcore_inverse_real_transform_f32")
      import
      integer(c_int32_t) :: rm_spectralcore_inverse_real_transform_f32
      real(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      integer(c_int32_t), value :: kind
      integer(c_int32_t), value :: norm
      real(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      complex(c_float), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(rm_detail), intent(inout) :: detail
    end function rm_spectralcore_inverse_real_transform_f32

    function rm_spectralcore_real_transform_u(x, x_len, std_dev, std_dev_len, kind, norm, out, out_len, out_std_dev, out_std_dev_len, scratch, scratch_len, detail) bind(C, name="rm_spectralcore_real_transform_u")
      import
      integer(c_int32_t) :: rm_spectralcore_real_transform_u
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_double), intent(in) :: std_dev(*)
      integer(c_size_t), value :: std_dev_len
      integer(c_int32_t), value :: kind
      integer(c_int32_t), value :: norm
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      real(c_double), intent(inout) :: out_std_dev(*)
      integer(c_size_t), value :: out_std_dev_len
      complex(c_double), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(rm_detail), intent(inout) :: detail
    end function rm_spectralcore_real_transform_u

    function rm_spectralcore_real_transform_u_f32(x, x_len, std_dev, std_dev_len, kind, norm, out, out_len, out_std_dev, out_std_dev_len, scratch, scratch_len, detail) bind(C, name="rm_spectralcore_real_transform_u_f32")
      import
      integer(c_int32_t) :: rm_spectralcore_real_transform_u_f32
      real(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_float), intent(in) :: std_dev(*)
      integer(c_size_t), value :: std_dev_len
      integer(c_int32_t), value :: kind
      integer(c_int32_t), value :: norm
      real(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      real(c_float), intent(inout) :: out_std_dev(*)
      integer(c_size_t), value :: out_std_dev_len
      complex(c_float), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(rm_detail), intent(inout) :: detail
    end function rm_spectralcore_real_transform_u_f32

    function rm_spectralcore_fftn(x, x_len, shape, ndim, axes, axes_len, direction, norm, out, out_len, scratch, scratch_len, detail) bind(C, name="rm_spectralcore_fftn")
      import
      integer(c_int32_t) :: rm_spectralcore_fftn
      complex(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      integer(c_size_t), intent(in) :: shape(*)
      integer(c_size_t), value :: ndim
      integer(c_size_t), intent(in) :: axes(*)
      integer(c_size_t), value :: axes_len
      integer(c_int32_t), value :: direction
      integer(c_int32_t), value :: norm
      complex(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      complex(c_double), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(rm_detail), intent(inout) :: detail
    end function rm_spectralcore_fftn

    function rm_spectralcore_fftn_f32(x, x_len, shape, ndim, axes, axes_len, direction, norm, out, out_len, scratch, scratch_len, detail) bind(C, name="rm_spectralcore_fftn_f32")
      import
      integer(c_int32_t) :: rm_spectralcore_fftn_f32
      complex(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      integer(c_size_t), intent(in) :: shape(*)
      integer(c_size_t), value :: ndim
      integer(c_size_t), intent(in) :: axes(*)
      integer(c_size_t), value :: axes_len
      integer(c_int32_t), value :: direction
      integer(c_int32_t), value :: norm
      complex(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      complex(c_float), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(rm_detail), intent(inout) :: detail
    end function rm_spectralcore_fftn_f32

    function rm_spectralcore_fftn_u(x, x_len, std_dev, std_dev_len, shape, ndim, axes, axes_len, direction, norm, out, out_len, variance, variance_len, scratch, scratch_len, detail) bind(C, name="rm_spectralcore_fftn_u")
      import
      integer(c_int32_t) :: rm_spectralcore_fftn_u
      complex(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      complex(c_double), intent(in) :: std_dev(*)
      integer(c_size_t), value :: std_dev_len
      integer(c_size_t), intent(in) :: shape(*)
      integer(c_size_t), value :: ndim
      integer(c_size_t), intent(in) :: axes(*)
      integer(c_size_t), value :: axes_len
      integer(c_int32_t), value :: direction
      integer(c_int32_t), value :: norm
      complex(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_variance64), intent(inout) :: variance(*)
      integer(c_size_t), value :: variance_len
      complex(c_double), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(rm_detail), intent(inout) :: detail
    end function rm_spectralcore_fftn_u

    function rm_spectralcore_fftn_u_f32(x, x_len, std_dev, std_dev_len, shape, ndim, axes, axes_len, direction, norm, out, out_len, variance, variance_len, scratch, scratch_len, detail) bind(C, name="rm_spectralcore_fftn_u_f32")
      import
      integer(c_int32_t) :: rm_spectralcore_fftn_u_f32
      complex(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      complex(c_float), intent(in) :: std_dev(*)
      integer(c_size_t), value :: std_dev_len
      integer(c_size_t), intent(in) :: shape(*)
      integer(c_size_t), value :: ndim
      integer(c_size_t), intent(in) :: axes(*)
      integer(c_size_t), value :: axes_len
      integer(c_int32_t), value :: direction
      integer(c_int32_t), value :: norm
      complex(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_variance32), intent(inout) :: variance(*)
      integer(c_size_t), value :: variance_len
      complex(c_float), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(rm_detail), intent(inout) :: detail
    end function rm_spectralcore_fftn_u_f32

    function rm_spectralcore_fftfreq(spacing, out, out_len, detail) bind(C, name="rm_spectralcore_fftfreq")
      import
      integer(c_int32_t) :: rm_spectralcore_fftfreq
      real(c_double), value :: spacing
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_detail), intent(inout) :: detail
    end function rm_spectralcore_fftfreq

    function rm_spectralcore_fftfreq_f32(spacing, out, out_len, detail) bind(C, name="rm_spectralcore_fftfreq_f32")
      import
      integer(c_int32_t) :: rm_spectralcore_fftfreq_f32
      real(c_float), value :: spacing
      real(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_detail), intent(inout) :: detail
    end function rm_spectralcore_fftfreq_f32

    function rm_spectralcore_rfftfreq(n, spacing, out, out_len, detail) bind(C, name="rm_spectralcore_rfftfreq")
      import
      integer(c_int32_t) :: rm_spectralcore_rfftfreq
      integer(c_size_t), value :: n
      real(c_double), value :: spacing
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_detail), intent(inout) :: detail
    end function rm_spectralcore_rfftfreq

    function rm_spectralcore_rfftfreq_f32(n, spacing, out, out_len, detail) bind(C, name="rm_spectralcore_rfftfreq_f32")
      import
      integer(c_int32_t) :: rm_spectralcore_rfftfreq_f32
      integer(c_size_t), value :: n
      real(c_float), value :: spacing
      real(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_detail), intent(inout) :: detail
    end function rm_spectralcore_rfftfreq_f32

    function rm_spectralcore_fftshift(x, x_len, shape, ndim, axes, axes_len, detail) bind(C, name="rm_spectralcore_fftshift")
      import
      integer(c_int32_t) :: rm_spectralcore_fftshift
      complex(c_double), intent(inout) :: x(*)
      integer(c_size_t), value :: x_len
      integer(c_size_t), intent(in) :: shape(*)
      integer(c_size_t), value :: ndim
      integer(c_size_t), intent(in) :: axes(*)
      integer(c_size_t), value :: axes_len
      type(rm_detail), intent(inout) :: detail
    end function rm_spectralcore_fftshift

    function rm_spectralcore_fftshift_f32(x, x_len, shape, ndim, axes, axes_len, detail) bind(C, name="rm_spectralcore_fftshift_f32")
      import
      integer(c_int32_t) :: rm_spectralcore_fftshift_f32
      complex(c_float), intent(inout) :: x(*)
      integer(c_size_t), value :: x_len
      integer(c_size_t), intent(in) :: shape(*)
      integer(c_size_t), value :: ndim
      integer(c_size_t), intent(in) :: axes(*)
      integer(c_size_t), value :: axes_len
      type(rm_detail), intent(inout) :: detail
    end function rm_spectralcore_fftshift_f32

    function rm_spectralcore_ifftshift(x, x_len, shape, ndim, axes, axes_len, detail) bind(C, name="rm_spectralcore_ifftshift")
      import
      integer(c_int32_t) :: rm_spectralcore_ifftshift
      complex(c_double), intent(inout) :: x(*)
      integer(c_size_t), value :: x_len
      integer(c_size_t), intent(in) :: shape(*)
      integer(c_size_t), value :: ndim
      integer(c_size_t), intent(in) :: axes(*)
      integer(c_size_t), value :: axes_len
      type(rm_detail), intent(inout) :: detail
    end function rm_spectralcore_ifftshift

    function rm_spectralcore_ifftshift_f32(x, x_len, shape, ndim, axes, axes_len, detail) bind(C, name="rm_spectralcore_ifftshift_f32")
      import
      integer(c_int32_t) :: rm_spectralcore_ifftshift_f32
      complex(c_float), intent(inout) :: x(*)
      integer(c_size_t), value :: x_len
      integer(c_size_t), intent(in) :: shape(*)
      integer(c_size_t), value :: ndim
      integer(c_size_t), intent(in) :: axes(*)
      integer(c_size_t), value :: axes_len
      type(rm_detail), intent(inout) :: detail
    end function rm_spectralcore_ifftshift_f32

    function rm_spectralcore_transform_axes(x, x_len, shape, ndim, kinds, kinds_len, norm, out, out_len, scratch, scratch_len, detail) bind(C, name="rm_spectralcore_transform_axes")
      import
      integer(c_int32_t) :: rm_spectralcore_transform_axes
      complex(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      integer(c_size_t), intent(in) :: shape(*)
      integer(c_size_t), value :: ndim
      integer(c_int32_t), intent(in) :: kinds(*)
      integer(c_size_t), value :: kinds_len
      integer(c_int32_t), value :: norm
      complex(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      complex(c_double), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(rm_detail), intent(inout) :: detail
    end function rm_spectralcore_transform_axes

    function rm_spectralcore_transform_axes_f32(x, x_len, shape, ndim, kinds, kinds_len, norm, out, out_len, scratch, scratch_len, detail) bind(C, name="rm_spectralcore_transform_axes_f32")
      import
      integer(c_int32_t) :: rm_spectralcore_transform_axes_f32
      complex(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      integer(c_size_t), intent(in) :: shape(*)
      integer(c_size_t), value :: ndim
      integer(c_int32_t), intent(in) :: kinds(*)
      integer(c_size_t), value :: kinds_len
      integer(c_int32_t), value :: norm
      complex(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      complex(c_float), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(rm_detail), intent(inout) :: detail
    end function rm_spectralcore_transform_axes_f32

    function rm_spectralcore_transform_axes_u(x, x_len, std_dev, std_dev_len, shape, ndim, kinds, kinds_len, norm, out, out_len, variance, variance_len, scratch, scratch_len, detail) bind(C, name="rm_spectralcore_transform_axes_u")
      import
      integer(c_int32_t) :: rm_spectralcore_transform_axes_u
      complex(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      complex(c_double), intent(in) :: std_dev(*)
      integer(c_size_t), value :: std_dev_len
      integer(c_size_t), intent(in) :: shape(*)
      integer(c_size_t), value :: ndim
      integer(c_int32_t), intent(in) :: kinds(*)
      integer(c_size_t), value :: kinds_len
      integer(c_int32_t), value :: norm
      complex(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_variance64), intent(inout) :: variance(*)
      integer(c_size_t), value :: variance_len
      complex(c_double), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(rm_detail), intent(inout) :: detail
    end function rm_spectralcore_transform_axes_u

    function rm_spectralcore_transform_axes_u_f32(x, x_len, std_dev, std_dev_len, shape, ndim, kinds, kinds_len, norm, out, out_len, variance, variance_len, scratch, scratch_len, detail) bind(C, name="rm_spectralcore_transform_axes_u_f32")
      import
      integer(c_int32_t) :: rm_spectralcore_transform_axes_u_f32
      complex(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      complex(c_float), intent(in) :: std_dev(*)
      integer(c_size_t), value :: std_dev_len
      integer(c_size_t), intent(in) :: shape(*)
      integer(c_size_t), value :: ndim
      integer(c_int32_t), intent(in) :: kinds(*)
      integer(c_size_t), value :: kinds_len
      integer(c_int32_t), value :: norm
      complex(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_variance32), intent(inout) :: variance(*)
      integer(c_size_t), value :: variance_len
      complex(c_float), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(rm_detail), intent(inout) :: detail
    end function rm_spectralcore_transform_axes_u_f32

    function rm_spectralcore_fft_batch(x, x_len, offsets, offsets_len, direction, norm, out, out_len, scratch, scratch_len, detail) bind(C, name="rm_spectralcore_fft_batch")
      import
      integer(c_int32_t) :: rm_spectralcore_fft_batch
      complex(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      integer(c_size_t), intent(in) :: offsets(*)
      integer(c_size_t), value :: offsets_len
      integer(c_int32_t), value :: direction
      integer(c_int32_t), value :: norm
      complex(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      complex(c_double), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(rm_detail), intent(inout) :: detail
    end function rm_spectralcore_fft_batch

    function rm_spectralcore_fft_batch_f32(x, x_len, offsets, offsets_len, direction, norm, out, out_len, scratch, scratch_len, detail) bind(C, name="rm_spectralcore_fft_batch_f32")
      import
      integer(c_int32_t) :: rm_spectralcore_fft_batch_f32
      complex(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      integer(c_size_t), intent(in) :: offsets(*)
      integer(c_size_t), value :: offsets_len
      integer(c_int32_t), value :: direction
      integer(c_int32_t), value :: norm
      complex(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      complex(c_float), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(rm_detail), intent(inout) :: detail
    end function rm_spectralcore_fft_batch_f32

    function rm_spectralcore_fft_batch_u(x, x_len, std_dev, std_dev_len, offsets, offsets_len, direction, norm, out, out_len, variance, variance_len, scratch, scratch_len, detail) bind(C, name="rm_spectralcore_fft_batch_u")
      import
      integer(c_int32_t) :: rm_spectralcore_fft_batch_u
      complex(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      complex(c_double), intent(in) :: std_dev(*)
      integer(c_size_t), value :: std_dev_len
      integer(c_size_t), intent(in) :: offsets(*)
      integer(c_size_t), value :: offsets_len
      integer(c_int32_t), value :: direction
      integer(c_int32_t), value :: norm
      complex(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_variance64), intent(inout) :: variance(*)
      integer(c_size_t), value :: variance_len
      complex(c_double), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(rm_detail), intent(inout) :: detail
    end function rm_spectralcore_fft_batch_u

    function rm_spectralcore_fft_batch_u_f32(x, x_len, std_dev, std_dev_len, offsets, offsets_len, direction, norm, out, out_len, variance, variance_len, scratch, scratch_len, detail) bind(C, name="rm_spectralcore_fft_batch_u_f32")
      import
      integer(c_int32_t) :: rm_spectralcore_fft_batch_u_f32
      complex(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      complex(c_float), intent(in) :: std_dev(*)
      integer(c_size_t), value :: std_dev_len
      integer(c_size_t), intent(in) :: offsets(*)
      integer(c_size_t), value :: offsets_len
      integer(c_int32_t), value :: direction
      integer(c_int32_t), value :: norm
      complex(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_variance32), intent(inout) :: variance(*)
      integer(c_size_t), value :: variance_len
      complex(c_float), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(rm_detail), intent(inout) :: detail
    end function rm_spectralcore_fft_batch_u_f32

    function rm_spectralcore_polar(value, variance, out, detail) bind(C, name="rm_spectralcore_polar")
      import
      integer(c_int32_t) :: rm_spectralcore_polar
      complex(c_double), value :: value
      type(rm_variance64), value :: variance
      type(rm_polar64), intent(inout) :: out
      type(rm_detail), intent(inout) :: detail
    end function rm_spectralcore_polar

    function rm_spectralcore_polar_f32(value, variance, out, detail) bind(C, name="rm_spectralcore_polar_f32")
      import
      integer(c_int32_t) :: rm_spectralcore_polar_f32
      complex(c_float), value :: value
      type(rm_variance32), value :: variance
      type(rm_polar32), intent(inout) :: out
      type(rm_detail), intent(inout) :: detail
    end function rm_spectralcore_polar_f32

    function rm_spectralcore_fft_scratch_len(n) bind(C, name="rm_spectralcore_fft_scratch_len")
      import
      integer(c_size_t) :: rm_spectralcore_fft_scratch_len
      integer(c_size_t), value :: n
    end function rm_spectralcore_fft_scratch_len

    function rm_spectralcore_real_scratch_len(n, kind) bind(C, name="rm_spectralcore_real_scratch_len")
      import
      integer(c_size_t) :: rm_spectralcore_real_scratch_len
      integer(c_size_t), value :: n
      integer(c_int32_t), value :: kind
    end function rm_spectralcore_real_scratch_len

    function rm_spectralcore_fftn_scratch_len(shape, ndim, axes, axes_len) bind(C, name="rm_spectralcore_fftn_scratch_len")
      import
      integer(c_size_t) :: rm_spectralcore_fftn_scratch_len
      integer(c_size_t), intent(in) :: shape(*)
      integer(c_size_t), value :: ndim
      integer(c_size_t), intent(in) :: axes(*)
      integer(c_size_t), value :: axes_len
    end function rm_spectralcore_fftn_scratch_len

    function rm_spectralcore_transform_axes_scratch_len(shape, ndim, kinds, kinds_len) bind(C, name="rm_spectralcore_transform_axes_scratch_len")
      import
      integer(c_size_t) :: rm_spectralcore_transform_axes_scratch_len
      integer(c_size_t), intent(in) :: shape(*)
      integer(c_size_t), value :: ndim
      integer(c_int32_t), intent(in) :: kinds(*)
      integer(c_size_t), value :: kinds_len
    end function rm_spectralcore_transform_axes_scratch_len

    function rm_spectralcore_fft_batch_scratch_len(offsets, offsets_len) bind(C, name="rm_spectralcore_fft_batch_scratch_len")
      import
      integer(c_size_t) :: rm_spectralcore_fft_batch_scratch_len
      integer(c_size_t), intent(in) :: offsets(*)
      integer(c_size_t), value :: offsets_len
    end function rm_spectralcore_fft_batch_scratch_len

    function rm_spectralcore_next_fast_len(n, out, detail) bind(C, name="rm_spectralcore_next_fast_len")
      import
      integer(c_int32_t) :: rm_spectralcore_next_fast_len
      integer(c_size_t), value :: n
      integer(c_size_t), intent(inout) :: out
      type(rm_detail), intent(inout) :: detail
    end function rm_spectralcore_next_fast_len

    function rm_spectralcore_rfftn(x, x_len, shape, ndim, axes, axes_len, norm, out, out_len, scratch, scratch_len, detail) bind(C, name="rm_spectralcore_rfftn")
      import
      integer(c_int32_t) :: rm_spectralcore_rfftn
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      integer(c_size_t), intent(in) :: shape(*)
      integer(c_size_t), value :: ndim
      integer(c_size_t), intent(in) :: axes(*)
      integer(c_size_t), value :: axes_len
      integer(c_int32_t), value :: norm
      complex(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      complex(c_double), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(rm_detail), intent(inout) :: detail(*)
    end function rm_spectralcore_rfftn

    function rm_spectralcore_rfftn_f32(x, x_len, shape, ndim, axes, axes_len, norm, out, out_len, scratch, scratch_len, detail) bind(C, name="rm_spectralcore_rfftn_f32")
      import
      integer(c_int32_t) :: rm_spectralcore_rfftn_f32
      real(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      integer(c_size_t), intent(in) :: shape(*)
      integer(c_size_t), value :: ndim
      integer(c_size_t), intent(in) :: axes(*)
      integer(c_size_t), value :: axes_len
      integer(c_int32_t), value :: norm
      complex(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      complex(c_float), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(rm_detail), intent(inout) :: detail(*)
    end function rm_spectralcore_rfftn_f32

    function rm_spectralcore_rfftn_u(x, x_len, std_dev, std_dev_len, shape, ndim, axes, axes_len, norm, out, out_len, variance, variance_len, scratch, scratch_len, detail) bind(C, name="rm_spectralcore_rfftn_u")
      import
      integer(c_int32_t) :: rm_spectralcore_rfftn_u
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_double), intent(in) :: std_dev(*)
      integer(c_size_t), value :: std_dev_len
      integer(c_size_t), intent(in) :: shape(*)
      integer(c_size_t), value :: ndim
      integer(c_size_t), intent(in) :: axes(*)
      integer(c_size_t), value :: axes_len
      integer(c_int32_t), value :: norm
      complex(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_variance64), intent(inout) :: variance(*)
      integer(c_size_t), value :: variance_len
      complex(c_double), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(rm_detail), intent(inout) :: detail(*)
    end function rm_spectralcore_rfftn_u

    function rm_spectralcore_rfftn_u_f32(x, x_len, std_dev, std_dev_len, shape, ndim, axes, axes_len, norm, out, out_len, variance, variance_len, scratch, scratch_len, detail) bind(C, name="rm_spectralcore_rfftn_u_f32")
      import
      integer(c_int32_t) :: rm_spectralcore_rfftn_u_f32
      real(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_float), intent(in) :: std_dev(*)
      integer(c_size_t), value :: std_dev_len
      integer(c_size_t), intent(in) :: shape(*)
      integer(c_size_t), value :: ndim
      integer(c_size_t), intent(in) :: axes(*)
      integer(c_size_t), value :: axes_len
      integer(c_int32_t), value :: norm
      complex(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_variance32), intent(inout) :: variance(*)
      integer(c_size_t), value :: variance_len
      complex(c_float), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(rm_detail), intent(inout) :: detail(*)
    end function rm_spectralcore_rfftn_u_f32

    function rm_spectralcore_irfftn(x, x_len, shape, ndim, axes, axes_len, norm, out, out_len, scratch, scratch_len, detail) bind(C, name="rm_spectralcore_irfftn")
      import
      integer(c_int32_t) :: rm_spectralcore_irfftn
      complex(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      integer(c_size_t), intent(in) :: shape(*)
      integer(c_size_t), value :: ndim
      integer(c_size_t), intent(in) :: axes(*)
      integer(c_size_t), value :: axes_len
      integer(c_int32_t), value :: norm
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      complex(c_double), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(rm_detail), intent(inout) :: detail(*)
    end function rm_spectralcore_irfftn

    function rm_spectralcore_irfftn_f32(x, x_len, shape, ndim, axes, axes_len, norm, out, out_len, scratch, scratch_len, detail) bind(C, name="rm_spectralcore_irfftn_f32")
      import
      integer(c_int32_t) :: rm_spectralcore_irfftn_f32
      complex(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      integer(c_size_t), intent(in) :: shape(*)
      integer(c_size_t), value :: ndim
      integer(c_size_t), intent(in) :: axes(*)
      integer(c_size_t), value :: axes_len
      integer(c_int32_t), value :: norm
      real(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      complex(c_float), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(rm_detail), intent(inout) :: detail(*)
    end function rm_spectralcore_irfftn_f32

    function rm_spectralcore_irfftn_u(x, x_len, std_dev, std_dev_len, shape, ndim, axes, axes_len, norm, out, out_len, out_std_dev, out_std_dev_len, scratch, scratch_len, detail) bind(C, name="rm_spectralcore_irfftn_u")
      import
      integer(c_int32_t) :: rm_spectralcore_irfftn_u
      complex(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      complex(c_double), intent(in) :: std_dev(*)
      integer(c_size_t), value :: std_dev_len
      integer(c_size_t), intent(in) :: shape(*)
      integer(c_size_t), value :: ndim
      integer(c_size_t), intent(in) :: axes(*)
      integer(c_size_t), value :: axes_len
      integer(c_int32_t), value :: norm
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      real(c_double), intent(inout) :: out_std_dev(*)
      integer(c_size_t), value :: out_std_dev_len
      complex(c_double), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(rm_detail), intent(inout) :: detail(*)
    end function rm_spectralcore_irfftn_u

    function rm_spectralcore_irfftn_u_f32(x, x_len, std_dev, std_dev_len, shape, ndim, axes, axes_len, norm, out, out_len, out_std_dev, out_std_dev_len, scratch, scratch_len, detail) bind(C, name="rm_spectralcore_irfftn_u_f32")
      import
      integer(c_int32_t) :: rm_spectralcore_irfftn_u_f32
      complex(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      complex(c_float), intent(in) :: std_dev(*)
      integer(c_size_t), value :: std_dev_len
      integer(c_size_t), intent(in) :: shape(*)
      integer(c_size_t), value :: ndim
      integer(c_size_t), intent(in) :: axes(*)
      integer(c_size_t), value :: axes_len
      integer(c_int32_t), value :: norm
      real(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      real(c_float), intent(inout) :: out_std_dev(*)
      integer(c_size_t), value :: out_std_dev_len
      complex(c_float), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(rm_detail), intent(inout) :: detail(*)
    end function rm_spectralcore_irfftn_u_f32

    function rm_spectralcore_hartley(x, x_len, norm, out, out_len, detail) bind(C, name="rm_spectralcore_hartley")
      import
      integer(c_int32_t) :: rm_spectralcore_hartley
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      integer(c_int32_t), value :: norm
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_detail), intent(inout) :: detail(*)
    end function rm_spectralcore_hartley

    function rm_spectralcore_hartley_f32(x, x_len, norm, out, out_len, detail) bind(C, name="rm_spectralcore_hartley_f32")
      import
      integer(c_int32_t) :: rm_spectralcore_hartley_f32
      real(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      integer(c_int32_t), value :: norm
      real(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_detail), intent(inout) :: detail(*)
    end function rm_spectralcore_hartley_f32

    function rm_spectralcore_inverse_hartley(x, x_len, norm, out, out_len, detail) bind(C, name="rm_spectralcore_inverse_hartley")
      import
      integer(c_int32_t) :: rm_spectralcore_inverse_hartley
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      integer(c_int32_t), value :: norm
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_detail), intent(inout) :: detail(*)
    end function rm_spectralcore_inverse_hartley

    function rm_spectralcore_inverse_hartley_f32(x, x_len, norm, out, out_len, detail) bind(C, name="rm_spectralcore_inverse_hartley_f32")
      import
      integer(c_int32_t) :: rm_spectralcore_inverse_hartley_f32
      real(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      integer(c_int32_t), value :: norm
      real(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_detail), intent(inout) :: detail(*)
    end function rm_spectralcore_inverse_hartley_f32

    function rm_spectralcore_hartley_u(x, x_len, std_dev, std_dev_len, norm, out, out_len, out_std_dev, out_std_dev_len, detail) bind(C, name="rm_spectralcore_hartley_u")
      import
      integer(c_int32_t) :: rm_spectralcore_hartley_u
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_double), intent(in) :: std_dev(*)
      integer(c_size_t), value :: std_dev_len
      integer(c_int32_t), value :: norm
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      real(c_double), intent(inout) :: out_std_dev(*)
      integer(c_size_t), value :: out_std_dev_len
      type(rm_detail), intent(inout) :: detail(*)
    end function rm_spectralcore_hartley_u

    function rm_spectralcore_hartley_u_f32(x, x_len, std_dev, std_dev_len, norm, out, out_len, out_std_dev, out_std_dev_len, detail) bind(C, name="rm_spectralcore_hartley_u_f32")
      import
      integer(c_int32_t) :: rm_spectralcore_hartley_u_f32
      real(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_float), intent(in) :: std_dev(*)
      integer(c_size_t), value :: std_dev_len
      integer(c_int32_t), value :: norm
      real(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      real(c_float), intent(inout) :: out_std_dev(*)
      integer(c_size_t), value :: out_std_dev_len
      type(rm_detail), intent(inout) :: detail(*)
    end function rm_spectralcore_hartley_u_f32

    function rm_spectralcore_mdct(x, x_len, window, window_len, out, out_len, detail) bind(C, name="rm_spectralcore_mdct")
      import
      integer(c_int32_t) :: rm_spectralcore_mdct
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_double), intent(in) :: window(*)
      integer(c_size_t), value :: window_len
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_detail), intent(inout) :: detail(*)
    end function rm_spectralcore_mdct

    function rm_spectralcore_mdct_f32(x, x_len, window, window_len, out, out_len, detail) bind(C, name="rm_spectralcore_mdct_f32")
      import
      integer(c_int32_t) :: rm_spectralcore_mdct_f32
      real(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_float), intent(in) :: window(*)
      integer(c_size_t), value :: window_len
      real(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_detail), intent(inout) :: detail(*)
    end function rm_spectralcore_mdct_f32

    function rm_spectralcore_imdct(x, x_len, window, window_len, out, out_len, detail) bind(C, name="rm_spectralcore_imdct")
      import
      integer(c_int32_t) :: rm_spectralcore_imdct
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_double), intent(in) :: window(*)
      integer(c_size_t), value :: window_len
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_detail), intent(inout) :: detail(*)
    end function rm_spectralcore_imdct

    function rm_spectralcore_imdct_f32(x, x_len, window, window_len, out, out_len, detail) bind(C, name="rm_spectralcore_imdct_f32")
      import
      integer(c_int32_t) :: rm_spectralcore_imdct_f32
      real(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_float), intent(in) :: window(*)
      integer(c_size_t), value :: window_len
      real(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_detail), intent(inout) :: detail(*)
    end function rm_spectralcore_imdct_f32

    function rm_spectralcore_walsh_hadamard(x, x_len, order, norm, out, out_len, detail) bind(C, name="rm_spectralcore_walsh_hadamard")
      import
      integer(c_int32_t) :: rm_spectralcore_walsh_hadamard
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      integer(c_int32_t), value :: order
      integer(c_int32_t), value :: norm
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_detail), intent(inout) :: detail(*)
    end function rm_spectralcore_walsh_hadamard

    function rm_spectralcore_walsh_hadamard_f32(x, x_len, order, norm, out, out_len, detail) bind(C, name="rm_spectralcore_walsh_hadamard_f32")
      import
      integer(c_int32_t) :: rm_spectralcore_walsh_hadamard_f32
      real(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      integer(c_int32_t), value :: order
      integer(c_int32_t), value :: norm
      real(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_detail), intent(inout) :: detail(*)
    end function rm_spectralcore_walsh_hadamard_f32

    function rm_spectralcore_inverse_walsh_hadamard(x, x_len, order, norm, out, out_len, detail) bind(C, name="rm_spectralcore_inverse_walsh_hadamard")
      import
      integer(c_int32_t) :: rm_spectralcore_inverse_walsh_hadamard
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      integer(c_int32_t), value :: order
      integer(c_int32_t), value :: norm
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_detail), intent(inout) :: detail(*)
    end function rm_spectralcore_inverse_walsh_hadamard

    function rm_spectralcore_inverse_walsh_hadamard_f32(x, x_len, order, norm, out, out_len, detail) bind(C, name="rm_spectralcore_inverse_walsh_hadamard_f32")
      import
      integer(c_int32_t) :: rm_spectralcore_inverse_walsh_hadamard_f32
      real(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      integer(c_int32_t), value :: order
      integer(c_int32_t), value :: norm
      real(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_detail), intent(inout) :: detail(*)
    end function rm_spectralcore_inverse_walsh_hadamard_f32

    function rm_spectralcore_rfftn_scratch_len(shape, ndim, axes, axes_len) bind(C, name="rm_spectralcore_rfftn_scratch_len")
      import
      integer(c_size_t) :: rm_spectralcore_rfftn_scratch_len
      integer(c_size_t), intent(in) :: shape(*)
      integer(c_size_t), value :: ndim
      integer(c_size_t), intent(in) :: axes(*)
      integer(c_size_t), value :: axes_len
    end function rm_spectralcore_rfftn_scratch_len

    function rm_spectralcore_irfftn_scratch_len(shape, ndim, axes, axes_len) bind(C, name="rm_spectralcore_irfftn_scratch_len")
      import
      integer(c_size_t) :: rm_spectralcore_irfftn_scratch_len
      integer(c_size_t), intent(in) :: shape(*)
      integer(c_size_t), value :: ndim
      integer(c_size_t), intent(in) :: axes(*)
      integer(c_size_t), value :: axes_len
    end function rm_spectralcore_irfftn_scratch_len
  end interface
end module ricemath_spectral_core_c
