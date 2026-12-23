! Fourier, cosine and sine transforms with exact output uncertainties (double precision).
! Each routine ends with `stat`: 0 is success. An error never stops the program.
! An optional `std_dev` argument gives the uncertainty of each input and asks for the output
! uncertainty in `variance` (complex results, shape (3, n): re, im, covariance) or in
! `out_std_dev` (real results).
module ricemath_spectral_core
  use, intrinsic :: iso_c_binding
  use ricemath_spectral_core_c
  implicit none
  private
  integer, parameter, public :: dp = c_double
  integer, parameter, public :: RM_OK = 0, RM_INVALID_INPUT = 1, RM_LENGTH = 2, RM_OVERFLOW = 3, &
    RM_NULL_POINTER = 4, RM_INTERNAL = 5
  integer, parameter, public :: RM_FORWARD = 0, RM_INVERSE = 1
  integer, parameter, public :: RM_NORM_BACKWARD = 0, RM_NORM_ORTHO = 1, RM_NORM_FORWARD = 2
  integer, parameter, public :: RM_DCT1 = 0, RM_DCT2 = 1, RM_DCT3 = 2, RM_DCT4 = 3, &
    RM_DST1 = 4, RM_DST2 = 5, RM_DST3 = 6, RM_DST4 = 7, &
    RM_DCT5 = 8, RM_DCT6 = 9, RM_DCT7 = 10, RM_DCT8 = 11, RM_DST5 = 12, RM_DST6 = 13, RM_DST7 = 14, RM_DST8 = 15
  integer, parameter, public :: RM_WALSH_NATURAL = 0, RM_WALSH_SEQUENCY = 1
  integer, parameter, public :: RM_AXIS_NONE = 0, RM_AXIS_FORWARD = 1, RM_AXIS_INVERSE = 2, RM_AXIS_REAL = 3
  public :: dft, fft, rfft, irfft, real_transform, inverse_real_transform, fftn, fftfreq, rfftfreq, &
    fftshift, ifftshift, transform_axes, fft_batch, polar, next_fast_len, rfftn, irfftn, hartley, &
    inverse_hartley, mdct, imdct, walsh_hadamard, inverse_walsh_hadamard

contains

  subroutine report(rc, d, stat, msg)
    integer(c_int32_t), intent(in) :: rc
    type(rm_detail), intent(in) :: d
    integer, intent(out) :: stat
    character(*), intent(out), optional :: msg
    integer :: i
    character(len=160) :: text
    stat = int(rc)
    if (.not. present(msg)) return
    msg = ''
    if (rc == 0) return
    text = ''
    do i = 1, 32
      if (d%argument(i) == c_null_char) exit
      text(i:i) = d%argument(i)
    end do
    msg = trim(text) // ': ' // cstring(d%reason)
  end subroutine report

  pure function cstring(a) result(s)
    character(kind=c_char), intent(in) :: a(:)
    character(len=size(a)) :: s
    integer :: i
    s = ''
    do i = 1, size(a)
      if (a(i) == c_null_char) exit
      s(i:i) = a(i)
    end do
    s = trim(s)
  end function cstring

  subroutine no_variance(stat, msg)
    integer, intent(out) :: stat
    character(*), intent(out), optional :: msg
    stat = RM_INVALID_INPUT
    if (present(msg)) msg = 'variance: is required when std_dev is given'
  end subroutine no_variance

  subroutine to_variance(v, variance)
    type(rm_variance64), intent(in) :: v(:)
    real(dp), intent(out) :: variance(:, :)
    integer :: i
    do i = 1, min(size(v), size(variance, 2))
      variance(:, i) = [v(i)%re, v(i)%im, v(i)%covariance]
    end do
  end subroutine to_variance

  ! Direct sum, any length. Slow for long input: use fft.
  subroutine dft(x, out, stat, direction, norm, std_dev, variance, msg)
    complex(dp), intent(in) :: x(:)
    complex(dp), intent(out) :: out(:)
    integer, intent(out) :: stat
    integer, intent(in), optional :: direction, norm
    complex(dp), intent(in), optional :: std_dev(:)
    real(dp), intent(out), optional :: variance(:, :)
    character(*), intent(out), optional :: msg
    type(rm_detail) :: d
    type(rm_variance64), allocatable :: v(:)
    integer(c_int32_t) :: rc, di, no
    di = RM_FORWARD; no = RM_NORM_BACKWARD
    if (present(direction)) di = direction
    if (present(norm)) no = norm
    if (present(std_dev)) then
      if (.not. present(variance)) then
        call no_variance(stat, msg); return
      end if
      allocate (v(size(variance, 2)))
      rc = rm_spectralcore_dft_direct_u(x, size(x, kind=c_size_t), std_dev, size(std_dev, kind=c_size_t), &
        di, no, out, size(out, kind=c_size_t), v, size(v, kind=c_size_t), d)
      call to_variance(v, variance)
    else
      rc = rm_spectralcore_dft_direct(x, size(x, kind=c_size_t), di, no, out, size(out, kind=c_size_t), d)
    end if
    call report(rc, d, stat, msg)
  end subroutine dft

  ! Fast transform of any length.
  subroutine fft(x, out, stat, direction, norm, std_dev, variance, msg)
    complex(dp), intent(in) :: x(:)
    complex(dp), intent(out) :: out(:)
    integer, intent(out) :: stat
    integer, intent(in), optional :: direction, norm
    complex(dp), intent(in), optional :: std_dev(:)
    real(dp), intent(out), optional :: variance(:, :)
    character(*), intent(out), optional :: msg
    type(rm_detail) :: d
    type(rm_variance64), allocatable :: v(:)
    complex(dp), allocatable :: scratch(:)
    integer(c_int32_t) :: rc, di, no
    di = RM_FORWARD; no = RM_NORM_BACKWARD
    if (present(direction)) di = direction
    if (present(norm)) no = norm
    allocate (scratch(rm_spectralcore_fft_scratch_len(size(x, kind=c_size_t))))
    if (present(std_dev)) then
      if (.not. present(variance)) then
        call no_variance(stat, msg); return
      end if
      allocate (v(size(variance, 2)))
      rc = rm_spectralcore_fft_u(x, size(x, kind=c_size_t), std_dev, size(std_dev, kind=c_size_t), di, no, &
        out, size(out, kind=c_size_t), v, size(v, kind=c_size_t), scratch, size(scratch, kind=c_size_t), d)
      call to_variance(v, variance)
    else
      rc = rm_spectralcore_fft(x, size(x, kind=c_size_t), di, no, out, size(out, kind=c_size_t), &
        scratch, size(scratch, kind=c_size_t), d)
    end if
    call report(rc, d, stat, msg)
  end subroutine fft

  ! Real input of length n; out has n/2 + 1 bins.
  subroutine rfft(x, out, stat, norm, std_dev, variance, msg)
    real(dp), intent(in) :: x(:)
    complex(dp), intent(out) :: out(:)
    integer, intent(out) :: stat
    integer, intent(in), optional :: norm
    real(dp), intent(in), optional :: std_dev(:)
    real(dp), intent(out), optional :: variance(:, :)
    character(*), intent(out), optional :: msg
    type(rm_detail) :: d
    type(rm_variance64), allocatable :: v(:)
    complex(dp), allocatable :: scratch(:)
    integer(c_int32_t) :: rc, no
    no = RM_NORM_BACKWARD
    if (present(norm)) no = norm
    allocate (scratch(rm_spectralcore_fft_scratch_len(size(x, kind=c_size_t))))
    if (present(std_dev)) then
      if (.not. present(variance)) then
        call no_variance(stat, msg); return
      end if
      allocate (v(size(variance, 2)))
      rc = rm_spectralcore_rfft_u(x, size(x, kind=c_size_t), std_dev, size(std_dev, kind=c_size_t), no, &
        out, size(out, kind=c_size_t), v, size(v, kind=c_size_t), scratch, size(scratch, kind=c_size_t), d)
      call to_variance(v, variance)
    else
      rc = rm_spectralcore_rfft(x, size(x, kind=c_size_t), no, out, size(out, kind=c_size_t), &
        scratch, size(scratch, kind=c_size_t), d)
    end if
    call report(rc, d, stat, msg)
  end subroutine rfft

  ! Inverse of rfft. The length of out gives the number of samples.
  subroutine irfft(x, out, stat, norm, std_dev, out_std_dev, msg)
    complex(dp), intent(in) :: x(:)
    real(dp), intent(out) :: out(:)
    integer, intent(out) :: stat
    integer, intent(in), optional :: norm
    complex(dp), intent(in), optional :: std_dev(:)
    real(dp), intent(out), optional :: out_std_dev(:)
    character(*), intent(out), optional :: msg
    type(rm_detail) :: d
    complex(dp), allocatable :: scratch(:)
    integer(c_int32_t) :: rc, no
    no = RM_NORM_BACKWARD
    if (present(norm)) no = norm
    allocate (scratch(rm_spectralcore_fft_scratch_len(size(out, kind=c_size_t))))
    if (present(std_dev)) then
      if (.not. present(out_std_dev)) then
        stat = RM_INVALID_INPUT
        if (present(msg)) msg = 'out_std_dev: is required when std_dev is given'
        return
      end if
      rc = rm_spectralcore_irfft_u(x, size(x, kind=c_size_t), std_dev, size(std_dev, kind=c_size_t), no, &
        out, size(out, kind=c_size_t), out_std_dev, size(out_std_dev, kind=c_size_t), &
        scratch, size(scratch, kind=c_size_t), d)
    else
      rc = rm_spectralcore_irfft(x, size(x, kind=c_size_t), no, out, size(out, kind=c_size_t), &
        scratch, size(scratch, kind=c_size_t), d)
    end if
    call report(rc, d, stat, msg)
  end subroutine irfft

  ! Cosine or sine transform: kind is RM_DCT1 .. RM_DST4.
  subroutine real_transform(x, out, kind, stat, norm, std_dev, out_std_dev, msg)
    real(dp), intent(in) :: x(:)
    real(dp), intent(out) :: out(:)
    integer, intent(in) :: kind
    integer, intent(out) :: stat
    integer, intent(in), optional :: norm
    real(dp), intent(in), optional :: std_dev(:)
    real(dp), intent(out), optional :: out_std_dev(:)
    character(*), intent(out), optional :: msg
    type(rm_detail) :: d
    complex(dp), allocatable :: scratch(:)
    integer(c_int32_t) :: rc, no
    no = RM_NORM_BACKWARD
    if (present(norm)) no = norm
    allocate (scratch(rm_spectralcore_real_scratch_len(size(x, kind=c_size_t), int(kind, c_int32_t))))
    if (present(std_dev)) then
      if (.not. present(out_std_dev)) then
        stat = RM_INVALID_INPUT
        if (present(msg)) msg = 'out_std_dev: is required when std_dev is given'
        return
      end if
      rc = rm_spectralcore_real_transform_u(x, size(x, kind=c_size_t), std_dev, size(std_dev, kind=c_size_t), &
        int(kind, c_int32_t), no, out, size(out, kind=c_size_t), out_std_dev, &
        size(out_std_dev, kind=c_size_t), scratch, size(scratch, kind=c_size_t), d)
    else
      rc = rm_spectralcore_real_transform(x, size(x, kind=c_size_t), int(kind, c_int32_t), no, out, &
        size(out, kind=c_size_t), scratch, size(scratch, kind=c_size_t), d)
    end if
    call report(rc, d, stat, msg)
  end subroutine real_transform

  subroutine inverse_real_transform(x, out, kind, stat, norm, msg)
    real(dp), intent(in) :: x(:)
    real(dp), intent(out) :: out(:)
    integer, intent(in) :: kind
    integer, intent(out) :: stat
    integer, intent(in), optional :: norm
    character(*), intent(out), optional :: msg
    type(rm_detail) :: d
    complex(dp), allocatable :: scratch(:)
    integer(c_int32_t) :: rc, no
    no = RM_NORM_BACKWARD
    if (present(norm)) no = norm
    allocate (scratch(rm_spectralcore_real_scratch_len(size(x, kind=c_size_t), int(kind, c_int32_t))))
    rc = rm_spectralcore_inverse_real_transform(x, size(x, kind=c_size_t), int(kind, c_int32_t), no, out, &
      size(out, kind=c_size_t), scratch, size(scratch, kind=c_size_t), d)
    call report(rc, d, stat, msg)
  end subroutine inverse_real_transform

  ! Transform over some axes. x is flat in C order (the last axis changes fastest).
  ! shape and axes count from 0.
  subroutine fftn(x, shape, axes, out, stat, direction, norm, std_dev, variance, msg)
    complex(dp), intent(in) :: x(:)
    integer, intent(in) :: shape(:), axes(:)
    complex(dp), intent(out) :: out(:)
    integer, intent(out) :: stat
    integer, intent(in), optional :: direction, norm
    complex(dp), intent(in), optional :: std_dev(:)
    real(dp), intent(out), optional :: variance(:, :)
    character(*), intent(out), optional :: msg
    type(rm_detail) :: d
    type(rm_variance64), allocatable :: v(:)
    complex(dp), allocatable :: scratch(:)
    integer(c_size_t) :: sh(size(shape)), ax(size(axes))
    integer(c_int32_t) :: rc, di, no
    di = RM_FORWARD; no = RM_NORM_BACKWARD
    if (present(direction)) di = direction
    if (present(norm)) no = norm
    sh = int(shape, c_size_t); ax = int(axes, c_size_t)
    allocate (scratch(rm_spectralcore_fftn_scratch_len(sh, size(sh, kind=c_size_t), ax, size(ax, kind=c_size_t))))
    if (present(std_dev)) then
      if (.not. present(variance)) then
        call no_variance(stat, msg); return
      end if
      allocate (v(size(variance, 2)))
      rc = rm_spectralcore_fftn_u(x, size(x, kind=c_size_t), std_dev, size(std_dev, kind=c_size_t), &
        sh, size(sh, kind=c_size_t), ax, size(ax, kind=c_size_t), di, no, out, size(out, kind=c_size_t), &
        v, size(v, kind=c_size_t), scratch, size(scratch, kind=c_size_t), d)
      call to_variance(v, variance)
    else
      rc = rm_spectralcore_fftn(x, size(x, kind=c_size_t), sh, size(sh, kind=c_size_t), ax, &
        size(ax, kind=c_size_t), di, no, out, size(out, kind=c_size_t), scratch, size(scratch, kind=c_size_t), d)
    end if
    call report(rc, d, stat, msg)
  end subroutine fftn

  ! Real N-d transform. x is real, flat in C order. The last of axes keeps n / 2 + 1 bins.
  subroutine rfftn(x, shape, axes, out, stat, norm, std_dev, variance, msg)
    real(dp), intent(in) :: x(:)
    integer, intent(in) :: shape(:), axes(:)
    complex(dp), intent(out) :: out(:)
    integer, intent(out) :: stat
    integer, intent(in), optional :: norm
    real(dp), intent(in), optional :: std_dev(:)
    real(dp), intent(out), optional :: variance(:, :)
    character(*), intent(out), optional :: msg
    type(rm_detail) :: d(1)
    type(rm_variance64), allocatable :: v(:)
    complex(dp), allocatable :: scratch(:)
    integer(c_size_t) :: sh(size(shape)), ax(size(axes))
    integer(c_int32_t) :: rc, no
    no = RM_NORM_BACKWARD
    if (present(norm)) no = norm
    sh = int(shape, c_size_t); ax = int(axes, c_size_t)
    allocate (scratch(rm_spectralcore_rfftn_scratch_len(sh, size(sh, kind=c_size_t), ax, size(ax, kind=c_size_t))))
    if (present(std_dev)) then
      if (.not. present(variance)) then
        call no_variance(stat, msg); return
      end if
      allocate (v(size(variance, 2)))
      rc = rm_spectralcore_rfftn_u(x, size(x, kind=c_size_t), std_dev, size(std_dev, kind=c_size_t), &
        sh, size(sh, kind=c_size_t), ax, size(ax, kind=c_size_t), no, out, size(out, kind=c_size_t), &
        v, size(v, kind=c_size_t), scratch, size(scratch, kind=c_size_t), d)
      call to_variance(v, variance)
    else
      rc = rm_spectralcore_rfftn(x, size(x, kind=c_size_t), sh, size(sh, kind=c_size_t), ax, &
        size(ax, kind=c_size_t), no, out, size(out, kind=c_size_t), scratch, size(scratch, kind=c_size_t), d)
    end if
    call report(rc, d(1), stat, msg)
  end subroutine rfftn

  ! Inverse of rfftn. shape is the shape of the real result out.
  subroutine irfftn(x, shape, axes, out, stat, norm, std_dev, out_std_dev, msg)
    complex(dp), intent(in) :: x(:)
    integer, intent(in) :: shape(:), axes(:)
    real(dp), intent(out) :: out(:)
    integer, intent(out) :: stat
    integer, intent(in), optional :: norm
    complex(dp), intent(in), optional :: std_dev(:)
    real(dp), intent(out), optional :: out_std_dev(:)
    character(*), intent(out), optional :: msg
    type(rm_detail) :: d(1)
    complex(dp), allocatable :: scratch(:)
    integer(c_size_t) :: sh(size(shape)), ax(size(axes))
    integer(c_int32_t) :: rc, no
    no = RM_NORM_BACKWARD
    if (present(norm)) no = norm
    sh = int(shape, c_size_t); ax = int(axes, c_size_t)
    allocate (scratch(rm_spectralcore_irfftn_scratch_len(sh, size(sh, kind=c_size_t), ax, size(ax, kind=c_size_t))))
    if (present(std_dev)) then
      if (.not. present(out_std_dev)) then
        stat = RM_INVALID_INPUT
        if (present(msg)) msg = 'out_std_dev: is required when std_dev is given'
        return
      end if
      rc = rm_spectralcore_irfftn_u(x, size(x, kind=c_size_t), std_dev, size(std_dev, kind=c_size_t), &
        sh, size(sh, kind=c_size_t), ax, size(ax, kind=c_size_t), no, out, size(out, kind=c_size_t), &
        out_std_dev, size(out_std_dev, kind=c_size_t), scratch, size(scratch, kind=c_size_t), d)
    else
      rc = rm_spectralcore_irfftn(x, size(x, kind=c_size_t), sh, size(sh, kind=c_size_t), ax, &
        size(ax, kind=c_size_t), no, out, size(out, kind=c_size_t), scratch, size(scratch, kind=c_size_t), d)
    end if
    call report(rc, d(1), stat, msg)
  end subroutine irfftn

  ! Hartley transform: sum of x(j) times (cos + sin) of 2 pi j k / n.
  subroutine hartley(x, out, stat, norm, std_dev, out_std_dev, msg)
    real(dp), intent(in) :: x(:)
    real(dp), intent(out) :: out(:)
    integer, intent(out) :: stat
    integer, intent(in), optional :: norm
    real(dp), intent(in), optional :: std_dev(:)
    real(dp), intent(out), optional :: out_std_dev(:)
    character(*), intent(out), optional :: msg
    type(rm_detail) :: d(1)
    integer(c_int32_t) :: rc, no
    no = RM_NORM_BACKWARD
    if (present(norm)) no = norm
    if (present(std_dev)) then
      if (.not. present(out_std_dev)) then
        stat = RM_INVALID_INPUT
        if (present(msg)) msg = 'out_std_dev: is required when std_dev is given'
        return
      end if
      rc = rm_spectralcore_hartley_u(x, size(x, kind=c_size_t), std_dev, size(std_dev, kind=c_size_t), no, &
        out, size(out, kind=c_size_t), out_std_dev, size(out_std_dev, kind=c_size_t), d)
    else
      rc = rm_spectralcore_hartley(x, size(x, kind=c_size_t), no, out, size(out, kind=c_size_t), d)
    end if
    call report(rc, d(1), stat, msg)
  end subroutine hartley

  subroutine inverse_hartley(x, out, stat, norm, msg)
    real(dp), intent(in) :: x(:)
    real(dp), intent(out) :: out(:)
    integer, intent(out) :: stat
    integer, intent(in), optional :: norm
    character(*), intent(out), optional :: msg
    type(rm_detail) :: d(1)
    integer(c_int32_t) :: rc, no
    no = RM_NORM_BACKWARD
    if (present(norm)) no = norm
    rc = rm_spectralcore_inverse_hartley(x, size(x, kind=c_size_t), no, out, size(out, kind=c_size_t), d)
    call report(rc, d(1), stat, msg)
  end subroutine inverse_hartley

  ! MDCT: 2n samples and 2n window values give n coefficients.
  subroutine mdct(x, window, out, stat, msg)
    real(dp), intent(in) :: x(:), window(:)
    real(dp), intent(out) :: out(:)
    integer, intent(out) :: stat
    character(*), intent(out), optional :: msg
    type(rm_detail) :: d(1)
    integer(c_int32_t) :: rc
    rc = rm_spectralcore_mdct(x, size(x, kind=c_size_t), window, size(window, kind=c_size_t), out, &
      size(out, kind=c_size_t), d)
    call report(rc, d(1), stat, msg)
  end subroutine mdct

  ! Inverse MDCT: n coefficients give 2n windowed samples.
  subroutine imdct(x, window, out, stat, msg)
    real(dp), intent(in) :: x(:), window(:)
    real(dp), intent(out) :: out(:)
    integer, intent(out) :: stat
    character(*), intent(out), optional :: msg
    type(rm_detail) :: d(1)
    integer(c_int32_t) :: rc
    rc = rm_spectralcore_imdct(x, size(x, kind=c_size_t), window, size(window, kind=c_size_t), out, &
      size(out, kind=c_size_t), d)
    call report(rc, d(1), stat, msg)
  end subroutine imdct

  ! Walsh-Hadamard transform. The length is a power of two. order is RM_WALSH_NATURAL or RM_WALSH_SEQUENCY.
  subroutine walsh_hadamard(x, out, stat, order, norm, msg)
    real(dp), intent(in) :: x(:)
    real(dp), intent(out) :: out(:)
    integer, intent(out) :: stat
    integer, intent(in), optional :: order, norm
    character(*), intent(out), optional :: msg
    type(rm_detail) :: d(1)
    integer(c_int32_t) :: rc, od, no
    od = RM_WALSH_NATURAL; no = RM_NORM_BACKWARD
    if (present(order)) od = order
    if (present(norm)) no = norm
    rc = rm_spectralcore_walsh_hadamard(x, size(x, kind=c_size_t), od, no, out, size(out, kind=c_size_t), d)
    call report(rc, d(1), stat, msg)
  end subroutine walsh_hadamard

  subroutine inverse_walsh_hadamard(x, out, stat, order, norm, msg)
    real(dp), intent(in) :: x(:)
    real(dp), intent(out) :: out(:)
    integer, intent(out) :: stat
    integer, intent(in), optional :: order, norm
    character(*), intent(out), optional :: msg
    type(rm_detail) :: d(1)
    integer(c_int32_t) :: rc, od, no
    od = RM_WALSH_NATURAL; no = RM_NORM_BACKWARD
    if (present(order)) od = order
    if (present(norm)) no = norm
    rc = rm_spectralcore_inverse_walsh_hadamard(x, size(x, kind=c_size_t), od, no, out, size(out, kind=c_size_t), d)
    call report(rc, d(1), stat, msg)
  end subroutine inverse_walsh_hadamard

  ! A different transform on each axis. kinds has one item for each axis:
  ! RM_AXIS_NONE, RM_AXIS_FORWARD, RM_AXIS_INVERSE, or RM_AXIS_REAL + RM_DCT1 .. RM_DST4.
  subroutine transform_axes(x, shape, kinds, out, stat, norm, std_dev, variance, msg)
    complex(dp), intent(in) :: x(:)
    integer, intent(in) :: shape(:), kinds(:)
    complex(dp), intent(out) :: out(:)
    integer, intent(out) :: stat
    integer, intent(in), optional :: norm
    complex(dp), intent(in), optional :: std_dev(:)
    real(dp), intent(out), optional :: variance(:, :)
    character(*), intent(out), optional :: msg
    type(rm_detail) :: d
    type(rm_variance64), allocatable :: v(:)
    complex(dp), allocatable :: scratch(:)
    integer(c_size_t) :: sh(size(shape))
    integer(c_int32_t) :: ka(size(kinds)), rc, no
    no = RM_NORM_BACKWARD
    if (present(norm)) no = norm
    sh = int(shape, c_size_t); ka = int(kinds, c_int32_t)
    allocate (scratch(rm_spectralcore_transform_axes_scratch_len(sh, size(sh, kind=c_size_t), ka, &
      size(ka, kind=c_size_t))))
    if (present(std_dev)) then
      if (.not. present(variance)) then
        call no_variance(stat, msg); return
      end if
      allocate (v(size(variance, 2)))
      rc = rm_spectralcore_transform_axes_u(x, size(x, kind=c_size_t), std_dev, size(std_dev, kind=c_size_t), &
        sh, size(sh, kind=c_size_t), ka, size(ka, kind=c_size_t), no, out, size(out, kind=c_size_t), &
        v, size(v, kind=c_size_t), scratch, size(scratch, kind=c_size_t), d)
      call to_variance(v, variance)
    else
      rc = rm_spectralcore_transform_axes(x, size(x, kind=c_size_t), sh, size(sh, kind=c_size_t), ka, &
        size(ka, kind=c_size_t), no, out, size(out, kind=c_size_t), scratch, size(scratch, kind=c_size_t), d)
    end if
    call report(rc, d, stat, msg)
  end subroutine transform_axes

  ! Many transforms of unequal length. offsets has batch + 1 items, from 0 to size(x).
  subroutine fft_batch(x, offsets, out, stat, direction, norm, std_dev, variance, msg)
    complex(dp), intent(in) :: x(:)
    integer, intent(in) :: offsets(:)
    complex(dp), intent(out) :: out(:)
    integer, intent(out) :: stat
    integer, intent(in), optional :: direction, norm
    complex(dp), intent(in), optional :: std_dev(:)
    real(dp), intent(out), optional :: variance(:, :)
    character(*), intent(out), optional :: msg
    type(rm_detail) :: d
    type(rm_variance64), allocatable :: v(:)
    complex(dp), allocatable :: scratch(:)
    integer(c_size_t) :: off(size(offsets))
    integer(c_int32_t) :: rc, di, no
    di = RM_FORWARD; no = RM_NORM_BACKWARD
    if (present(direction)) di = direction
    if (present(norm)) no = norm
    off = int(offsets, c_size_t)
    allocate (scratch(rm_spectralcore_fft_batch_scratch_len(off, size(off, kind=c_size_t))))
    if (present(std_dev)) then
      if (.not. present(variance)) then
        call no_variance(stat, msg); return
      end if
      allocate (v(size(variance, 2)))
      rc = rm_spectralcore_fft_batch_u(x, size(x, kind=c_size_t), std_dev, size(std_dev, kind=c_size_t), &
        off, size(off, kind=c_size_t), di, no, out, size(out, kind=c_size_t), v, size(v, kind=c_size_t), &
        scratch, size(scratch, kind=c_size_t), d)
      call to_variance(v, variance)
    else
      rc = rm_spectralcore_fft_batch(x, size(x, kind=c_size_t), off, size(off, kind=c_size_t), di, no, &
        out, size(out, kind=c_size_t), scratch, size(scratch, kind=c_size_t), d)
    end if
    call report(rc, d, stat, msg)
  end subroutine fft_batch

  ! Sample frequencies in cycles per unit: size(out) is the number of samples.
  subroutine fftfreq(spacing, out, stat, msg)
    real(dp), intent(in) :: spacing
    real(dp), intent(out) :: out(:)
    integer, intent(out) :: stat
    character(*), intent(out), optional :: msg
    type(rm_detail) :: d
    call report(rm_spectralcore_fftfreq(spacing, out, size(out, kind=c_size_t), d), d, stat, msg)
  end subroutine fftfreq

  ! Frequencies of rfft for n samples: size(out) is n/2 + 1.
  subroutine rfftfreq(n, spacing, out, stat, msg)
    integer, intent(in) :: n
    real(dp), intent(in) :: spacing
    real(dp), intent(out) :: out(:)
    integer, intent(out) :: stat
    character(*), intent(out), optional :: msg
    type(rm_detail) :: d
    call report(rm_spectralcore_rfftfreq(int(n, c_size_t), spacing, out, size(out, kind=c_size_t), d), &
      d, stat, msg)
  end subroutine rfftfreq

  ! Moves the zero frequency to the centre, in place.
  subroutine fftshift(x, shape, axes, stat, msg)
    complex(dp), intent(inout) :: x(:)
    integer, intent(in) :: shape(:), axes(:)
    integer, intent(out) :: stat
    character(*), intent(out), optional :: msg
    type(rm_detail) :: d
    integer(c_size_t) :: sh(size(shape)), ax(size(axes))
    sh = int(shape, c_size_t); ax = int(axes, c_size_t)
    call report(rm_spectralcore_fftshift(x, size(x, kind=c_size_t), sh, size(sh, kind=c_size_t), ax, &
      size(ax, kind=c_size_t), d), d, stat, msg)
  end subroutine fftshift

  subroutine ifftshift(x, shape, axes, stat, msg)
    complex(dp), intent(inout) :: x(:)
    integer, intent(in) :: shape(:), axes(:)
    integer, intent(out) :: stat
    character(*), intent(out), optional :: msg
    type(rm_detail) :: d
    integer(c_size_t) :: sh(size(shape)), ax(size(axes))
    sh = int(shape, c_size_t); ax = int(axes, c_size_t)
    call report(rm_spectralcore_ifftshift(x, size(x, kind=c_size_t), sh, size(sh, kind=c_size_t), ax, &
      size(ax, kind=c_size_t), d), d, stat, msg)
  end subroutine ifftshift

  ! Amplitude and phase of one complex value with its variance (var_re, var_im, covariance).
  ! out is [amplitude, amplitude_std_dev, phase, phase_std_dev]; the phase is in radians.
  subroutine polar(value, variance, out, stat, msg)
    complex(dp), intent(in) :: value
    real(dp), intent(in) :: variance(3)
    real(dp), intent(out) :: out(4)
    integer, intent(out) :: stat
    character(*), intent(out), optional :: msg
    type(rm_detail) :: d
    type(rm_polar64) :: p
    type(rm_variance64) :: v
    integer(c_int32_t) :: rc
    v = rm_variance64(variance(1), variance(2), variance(3))
    p = rm_polar64(0.0_dp, 0.0_dp, 0.0_dp, 0.0_dp)
    rc = rm_spectralcore_polar(value, v, p, d)
    out = [p%amplitude, p%amplitude_std_dev, p%phase, p%phase_std_dev]
    call report(rc, d, stat, msg)
  end subroutine polar

  ! The next length that is a product of 2, 3 and 5 and is at least n.
  subroutine next_fast_len(n, out, stat, msg)
    integer, intent(in) :: n
    integer, intent(out) :: out
    integer, intent(out) :: stat
    character(*), intent(out), optional :: msg
    type(rm_detail) :: d
    integer(c_size_t) :: r
    integer(c_int32_t) :: rc
    r = 0
    rc = rm_spectralcore_next_fast_len(int(n, c_size_t), r, d)
    out = int(r)
    call report(rc, d, stat, msg)
  end subroutine next_fast_len

end module ricemath_spectral_core
