! Given the fixtures of tests/fixtures/values.tsv, when Fortran replays them, then the results match
! the limits of the other languages. Also: bad input gives a status, the process goes on.
! The fixture path is the first argument, else ../tests/fixtures/values.tsv.
program check
  use, intrinsic :: iso_c_binding
  use ricemath_spectral_core
  use ricemath_spectral_core_c, only: rm_spectralcore_fft_f32, rm_spectralcore_fft_scratch_len, rm_detail
  implicit none
  integer, parameter :: LINE_LEN = 40000
  real(dp), parameter :: EPS = epsilon(1.0_dp)
  integer :: failures = 0, replayed(8) = 0
  character(len=LINE_LEN) :: line
  character(len=1000) :: path
  integer :: u, ios, t1, t2, t3, t4

  path = '../tests/fixtures/values.tsv'
  if (command_argument_count() > 0) call get_command_argument(1, path)
  open (newunit=u, file=trim(path), status='old', action='read', iostat=ios)
  if (ios /= 0) then
    print '(a)', 'FAIL: cannot open the fixture file ' // trim(path)
    stop 1
  end if
  read (u, '(a)', iostat=ios) line
  read (u, '(a)', iostat=ios) line
  do
    read (u, '(a)', iostat=ios) line
    if (ios /= 0) exit
    if (len_trim(line) == 0) cycle
    t1 = index(line, achar(9))
    t2 = t1 + index(line(t1 + 1:), achar(9))
    t3 = t2 + index(line(t2 + 1:), achar(9))
    t4 = t3 + index(line(t3 + 1:), achar(9))
    call replay(line(1:t1 - 1), line(t1 + 1:t2 - 1), line(t3 + 1:t4 - 1), line(t4 + 1:))
  end do
  close (u)
  if (any(replayed(1:7) == 0)) call fail('a fixture group was not replayed')
  print '(a,8i5)', 'fixture rows replayed (dft rfft real fftn mixed freq next polar):', replayed
  call test_uncertainty()
  call test_other()
  call test_errors()
  call test_new_transforms()
  call test_single_precision()
  if (failures > 0) then
    print '(a,i0,a)', 'FAILED: ', failures, ' check(s)'
    stop 1
  end if
  print '(a)', 'ALL FORTRAN CHECKS PASSED'

contains

  subroutine fail(what)
    character(*), intent(in) :: what
    failures = failures + 1
    print '(a)', 'FAIL: ' // what
  end subroutine fail

  subroutine nums(s, v)
    character(*), intent(in) :: s
    real(dp), allocatable, intent(out) :: v(:)
    character(len=len(s)) :: w
    integer :: i, n
    logical :: inside
    w = s
    do i = 1, len(w)
      if (w(i:i) == ',' .or. w(i:i) == ';') w(i:i) = ' '
    end do
    n = 0; inside = .false.
    do i = 1, len_trim(w)
      if (w(i:i) /= ' ') then
        if (.not. inside) n = n + 1
        inside = .true.
      else
        inside = .false.
      end if
    end do
    allocate (v(n))
    if (n > 0) read (w, *) v
  end subroutine nums

  subroutine to_complex(v, z)
    real(dp), intent(in) :: v(:)
    complex(dp), allocatable, intent(out) :: z(:)
    integer :: i
    allocate (z(size(v) / 2))
    do i = 1, size(z)
      z(i) = cmplx(v(2 * i - 1), v(2 * i), dp)
    end do
  end subroutine to_complex

  function flat(z) result(v)
    complex(dp), intent(in) :: z(:)
    real(dp) :: v(2 * size(z))
    integer :: i
    do i = 1, size(z)
      v(2 * i - 1) = real(z(i)); v(2 * i) = aimag(z(i))
    end do
  end function flat

  function split(s, k) result(piece)
    character(*), intent(in) :: s
    integer, intent(in) :: k
    character(len=len(s)) :: piece
    integer :: i, start, count
    piece = ''
    start = 1; count = 1
    do i = 1, len_trim(s) + 1
      if (i > len_trim(s) .or. s(min(i, len(s)):min(i, len(s))) == ';') then
        if (count == k) then
          piece = s(start:i - 1)
          return
        end if
        count = count + 1
        start = i + 1
      end if
    end do
  end function split

  integer function kind_code(name)
    character(*), intent(in) :: name
    select case (trim(name))
    case ('dct1'); kind_code = RM_DCT1
    case ('dct2'); kind_code = RM_DCT2
    case ('dct3'); kind_code = RM_DCT3
    case ('dct4'); kind_code = RM_DCT4
    case ('dst1'); kind_code = RM_DST1
    case ('dst2'); kind_code = RM_DST2
    case ('dst3'); kind_code = RM_DST3
    case ('dst4'); kind_code = RM_DST4
    case default; kind_code = -1
    end select
  end function kind_code

  integer function axis_code(name)
    character(*), intent(in) :: name
    select case (trim(name))
    case ('none'); axis_code = RM_AXIS_NONE
    case ('fft'); axis_code = RM_AXIS_FORWARD
    case ('ifft'); axis_code = RM_AXIS_INVERSE
    case default; axis_code = RM_AXIS_REAL + kind_code(name)
    end select
  end function axis_code

  integer function norm_code(name)
    character(*), intent(in) :: name
    select case (trim(name))
    case ('ortho'); norm_code = RM_NORM_ORTHO
    case ('forward'); norm_code = RM_NORM_FORWARD
    case default; norm_code = RM_NORM_BACKWARD
    end select
  end function norm_code

  subroutine near(label, got, want, mult, scale)
    character(*), intent(in) :: label
    real(dp), intent(in) :: got(:), want(:), mult, scale
    integer :: i
    if (size(got) /= size(want)) then
      call fail(label // ': length differs'); return
    end if
    do i = 1, size(got)
      if (abs(got(i) - want(i)) > mult * EPS * scale) then
        call fail(label // ': value differs'); return
      end if
    end do
  end subroutine near

  subroutine replay(fn, args, value, scale_text)
    character(*), intent(in) :: fn, args, value, scale_text
    real(dp), allocatable :: want(:), xr(:), tmp(:), out_r(:), sh_r(:), ax_r(:), pr(:)
    complex(dp), allocatable :: x(:), out(:), z(:)
    integer, allocatable :: shape(:), axes(:), kinds(:)
    real(dp) :: scale
    integer :: stat, i, n, fast, nk
    character(len=40) :: names(8)
    character(len=len(args)) :: a3
    if (len_trim(scale_text) > 0) then
      read (scale_text, *) scale
    else
      scale = 1.0_dp
    end if
    call nums(value, want)
    select case (fn)
    case ('dft')
      call nums(split(args, 3), tmp); call to_complex(tmp, x)
      allocate (out(size(x)))
      i = merge(RM_INVERSE, RM_FORWARD, trim(split(args, 1)) == 'inverse')
      call dft(x, out, stat, direction=i, norm=norm_code(split(args, 2)))
      if (stat /= 0) call fail('dft status')
      call near('dft', flat(out), want, 8.0_dp, scale)
      call fft(x, out, stat, direction=i, norm=norm_code(split(args, 2)))
      if (stat /= 0) call fail('fft status')
      call near('fft', flat(out), want, 16.0_dp, scale)
      replayed(1) = replayed(1) + 1
    case ('rfft')
      call nums(args, xr)
      allocate (out(size(xr) / 2 + 1))
      call rfft(xr, out, stat)
      if (stat /= 0) call fail('rfft status')
      call near('rfft', flat(out), want, 16.0_dp, scale)
      allocate (out_r(size(xr)))
      call irfft(out, out_r, stat)
      call near('irfft round trip', out_r, xr, 16.0_dp, scale)
      replayed(2) = replayed(2) + 1
    case ('real_transform')
      call nums(split(args, 2), xr)
      allocate (out_r(size(xr)), tmp(size(xr)))
      call real_transform(xr, out_r, kind_code(split(args, 1)), stat)
      if (stat /= 0) call fail('real_transform status')
      call near('real_transform', out_r, want, 48.0_dp, scale)
      call inverse_real_transform(out_r, tmp, kind_code(split(args, 1)), stat)
      if (stat /= 0) call fail('inverse_real_transform status')
      call near('inverse_real_transform round trip', tmp, xr, 96.0_dp, scale)
      replayed(3) = replayed(3) + 1
    case ('fftn')
      call nums(split(args, 1), sh_r); call nums(split(args, 2), ax_r)
      call nums(split(args, 3), tmp); call to_complex(tmp, x)
      shape = nint(sh_r); axes = nint(ax_r)
      allocate (out(size(x)))
      call fftn(x, shape, axes, out, stat)
      if (stat /= 0) call fail('fftn status')
      call near('fftn', flat(out), want, 16.0_dp, scale)
      replayed(4) = replayed(4) + 1
    case ('mixed')
      call nums(split(args, 1), sh_r); shape = nint(sh_r)
      a3 = split(args, 2)
      nk = 1
      do i = 1, len_trim(a3)
        if (a3(i:i) == ',') nk = nk + 1
      end do
      allocate (kinds(nk))
      call comma_names(a3, names, nk)
      do i = 1, nk
        kinds(i) = axis_code(names(i))
      end do
      call nums(split(args, 3), tmp); call to_complex(tmp, x)
      allocate (out(size(x)))
      call transform_axes(x, shape, kinds, out, stat)
      if (stat /= 0) call fail('transform_axes status')
      call near('transform_axes', flat(out), want, 16.0_dp, scale)
      replayed(5) = replayed(5) + 1
    case ('fftfreq', 'rfftfreq')
      call nums(args, tmp)
      n = nint(tmp(1))
      allocate (out_r(size(want)))
      if (fn == 'fftfreq') then
        call fftfreq(tmp(2), out_r, stat)
        ! The C function takes the spacing and the length of out: n is size(want).
        if (size(want) /= n) call fail('fftfreq length')
      else
        call rfftfreq(n, tmp(2), out_r, stat)
      end if
      if (stat /= 0) call fail('freq status')
      call near(fn, out_r, want, 0.0_dp, 1.0_dp)
      replayed(6) = replayed(6) + 1
    case ('next_fast_len')
      call nums(args, tmp)
      call next_fast_len(nint(tmp(1)), fast, stat)
      if (stat /= 0 .or. fast /= nint(want(1))) call fail('next_fast_len')
      replayed(7) = replayed(7) + 1
    case ('polar')
      call nums(args, tmp)
      allocate (pr(4))
      call polar(cmplx(tmp(1), tmp(2), dp), tmp(3:5), pr, stat)
      if (stat /= 0) call fail('polar status')
      do i = 1, 4
        if (abs(pr(i) - want(i)) > 1.0e-14_dp * (1.0_dp + abs(want(i)))) call fail('polar value')
      end do
      replayed(8) = replayed(8) + 1
    end select
    if (.false.) z = x
  end subroutine replay

  subroutine comma_names(s, names, n)
    character(*), intent(in) :: s
    character(len=40), intent(out) :: names(:)
    integer, intent(in) :: n
    integer :: i, k, start
    names = ''
    k = 1; start = 1
    do i = 1, len_trim(s) + 1
      if (i > len_trim(s) .or. s(min(i, len(s)):min(i, len(s))) == ',') then
        if (k <= n) names(k) = s(start:i - 1)
        k = k + 1; start = i + 1
      end if
    end do
  end subroutine comma_names

  ! The std_dev form agrees with a hand result: one sample with variance sigma^2 in re and im.
  subroutine test_uncertainty()
    complex(dp) :: x(4), sd(4), out(4)
    real(dp) :: variance(3, 4), xr(4), sr(4), cr(3), rs(4)
    real(dp) :: o_std(4)
    complex(dp) :: spec(3)
    integer :: stat
    x = [(1, 0), (2, 0), (3, 0), (4, 0)]
    sd = cmplx(0.5_dp, 0.0_dp, dp)
    call fft(x, out, stat, std_dev=sd, variance=variance)
    if (stat /= 0) call fail('fft_u status')
    ! Backward norm, forward direction: each output re variance is the sum of the input variances.
    ! Bin 0 sums the four input variances (0.25 each) into re; every bin keeps re + im = 1.
    if (abs(variance(1, 1) - 1.0_dp) > 1.0e-14_dp) call fail('fft_u variance re')
    if (abs(variance(2, 1)) > 1.0e-14_dp) call fail('fft_u variance im of real std_dev')
    if (any(abs(variance(1, :) + variance(2, :) - 1.0_dp) > 1.0e-14_dp)) call fail('fft_u variance total')
    if (abs(out(1) - 10.0_dp) > 1.0e-14_dp) call fail('fft_u value')
    call dft(x, out, stat, std_dev=sd, variance=variance)
    if (stat /= 0 .or. abs(variance(1, 1) - 1.0_dp) > 1.0e-14_dp) call fail('dft_u')
    xr = [1.0_dp, 2.0_dp, 3.0_dp, 4.0_dp]; sr = 0.5_dp
    call rfft(xr, spec, stat, std_dev=sr, variance=variance(:, 1:3))
    if (stat /= 0 .or. abs(variance(1, 1) - 1.0_dp) > 1.0e-14_dp) call fail('rfft_u')
    call irfft(spec, rs, stat, std_dev=cmplx(sr(1:3), 0.0_dp, dp), out_std_dev=o_std)
    if (stat /= 0 .or. abs(rs(1) - 1.0_dp) > 1.0e-14_dp .or. o_std(1) < 0.0_dp) call fail('irfft_u')
    call real_transform(xr, rs, RM_DCT2, stat, std_dev=sr, out_std_dev=o_std)
    if (stat /= 0 .or. any(o_std < 0.0_dp)) call fail('real_transform_u')
    call fftn(x, [4], [0], out, stat, std_dev=sd, variance=variance)
    if (stat /= 0 .or. abs(variance(1, 1) - 1.0_dp) > 1.0e-14_dp) call fail('fftn_u')
    call transform_axes(x, [4], [RM_AXIS_FORWARD], out, stat, std_dev=sd, variance=variance)
    if (stat /= 0 .or. abs(variance(1, 1) - 1.0_dp) > 1.0e-14_dp) call fail('transform_axes_u')
    call fft_batch(x, [0, 1, 4], out, stat, std_dev=sd, variance=variance)
    if (stat /= 0 .or. abs(variance(1, 2) - 0.75_dp) > 1.0e-14_dp) call fail('fft_batch_u')
    ! std_dev without variance is an error, not a stop.
    call fft(x, out, stat, std_dev=sd)
    if (stat /= RM_INVALID_INPUT) call fail('std_dev without variance')
    cr = 0.0_dp
  end subroutine test_uncertainty

  subroutine test_other()
    complex(dp) :: x(6), y(6), batch(5), bout(5)
    integer :: stat
    x = [(1, 0), (2, 0), (3, 0), (4, 0), (5, 0), (6, 0)]
    y = x
    call fftshift(y, [6], [0], stat)
    if (stat /= 0 .or. real(y(1)) /= 4.0_dp .or. real(y(4)) /= 1.0_dp) call fail('fftshift')
    call ifftshift(y, [6], [0], stat)
    if (stat /= 0 .or. any(real(y) /= real(x))) call fail('ifftshift')
    batch = [(1, 0), (2, 0), (3, 0), (4, 0), (5, 0)]
    call fft_batch(batch, [0, 2, 5], bout, stat)
    if (stat /= 0 .or. abs(real(bout(1)) - 3.0_dp) > 1.0e-14_dp .or. abs(real(bout(3)) - 12.0_dp) > 1.0e-14_dp) &
      call fail('fft_batch')
  end subroutine test_other

  subroutine test_new_transforms()
    real(dp) :: xr(8), h(8), back(8), w(8), sd(8), osd(8), co(8), rr(8), win(8), m(4), im(8)
    complex(dp) :: f(8), spec(6), full(8), half(8)
    real(dp) :: var(3, 6)
    integer :: stat, k, kind
    character(len=200) :: msg
    xr = [1.0_dp, -2.0_dp, 0.5_dp, 4.0_dp, 3.0_dp, -1.0_dp, 2.0_dp, 0.25_dp]
    ! Hartley agrees with the Fourier transform: H = Re F - Im F.
    call hartley(xr, h, stat)
    if (stat /= 0) call fail('hartley status')
    f = cmplx(xr, 0.0_dp, dp)
    call fft(f, full, stat)
    if (any(abs(h - (real(full, dp) - aimag(full))) > 1.0e-12_dp)) call fail('hartley against fft')
    call inverse_hartley(h, back, stat)
    if (stat /= 0 .or. any(abs(back - xr) > 1.0e-12_dp)) call fail('inverse_hartley round trip')
    sd = 0.1_dp
    call hartley(xr, h, stat, std_dev=sd, out_std_dev=osd)
    if (stat /= 0 .or. any(osd <= 0.0_dp)) call fail('hartley_u')
    ! Walsh-Hadamard: the transform of a unit impulse is all ones, and it inverts.
    co = 0.0_dp; co(1) = 1.0_dp
    call walsh_hadamard(co, w, stat)
    if (stat /= 0 .or. any(abs(w - 1.0_dp) > 1.0e-14_dp)) call fail('walsh_hadamard impulse')
    do k = RM_WALSH_NATURAL, RM_WALSH_SEQUENCY
      call walsh_hadamard(xr, w, stat, order=k, norm=RM_NORM_ORTHO)
      call inverse_walsh_hadamard(w, back, stat, order=k, norm=RM_NORM_ORTHO)
      if (stat /= 0 .or. any(abs(back - xr) > 1.0e-12_dp)) call fail('walsh_hadamard round trip')
    end do
    ! Cosine and sine transforms of types V to VIII invert.
    do kind = RM_DCT5, RM_DST8
      call real_transform(xr, w, kind, stat)
      if (stat /= 0) call fail('real_transform type V to VIII status')
      call inverse_real_transform(w, back, kind, stat)
      if (stat /= 0 .or. any(abs(back - xr) > 1.0e-10_dp)) call fail('real_transform type V to VIII round trip')
    end do
    ! MDCT of 2n samples gives n coefficients; the inverse gives 2n samples.
    do k = 1, 8
      win(k) = sin(acos(-1.0_dp) * (real(k, dp) - 0.5_dp) / 8.0_dp)
    end do
    call mdct(xr, win, m, stat)
    if (stat /= 0) call fail('mdct status')
    call imdct(m, win, im, stat)
    if (stat /= 0) call fail('imdct status')
    call mdct(xr, win(1:4), m, stat, msg=msg)
    if (stat == 0) call fail('mdct window length: ' // trim(msg))
    ! rfftn over both axes of a 2 by 4 array agrees with fftn.
    rr = [1.0_dp, 2.0_dp, 3.0_dp, 4.0_dp, 5.0_dp, 6.0_dp, 7.0_dp, 8.0_dp]
    call rfftn(rr, [2, 4], [0, 1], spec, stat)
    if (stat /= 0) call fail('rfftn status')
    call fftn(cmplx(rr, 0.0_dp, dp), [2, 4], [0, 1], half, stat)
    if (any(abs(spec(1:3) - half(1:3)) > 1.0e-12_dp) .or. any(abs(spec(4:6) - half(5:7)) > 1.0e-12_dp)) &
      call fail('rfftn against fftn')
    call irfftn(spec, [2, 4], [0, 1], back, stat)
    if (stat /= 0 .or. any(abs(back - rr) > 1.0e-12_dp)) call fail('irfftn round trip')
    call rfftn(rr, [2, 4], [0, 1], spec, stat, std_dev=0.5_dp * [1, 1, 1, 1, 1, 1, 1, 1], variance=var)
    if (stat /= 0 .or. any(var(1, :) < 0.0_dp)) call fail('rfftn_u')
    call irfftn(spec, [2, 4], [0, 1], back, stat, std_dev=cmplx(0.5_dp, 0.0_dp, dp) * [1, 1, 1, 1, 1, 1], &
      out_std_dev=osd)
    if (stat /= 0 .or. any(osd < 0.0_dp)) call fail('irfftn_u')
    ! Errors.
    call walsh_hadamard(xr(1:3), w(1:3), stat, msg=msg)
    if (stat == 0) call fail('walsh_hadamard length 3')
    call hartley(xr, h(1:3), stat)
    if (stat /= RM_LENGTH) call fail('hartley output length')
    call hartley(xr, h, stat, norm=9, msg=msg)
    if (stat /= RM_INVALID_INPUT .or. index(msg, 'norm') == 0) call fail('hartley bad norm')
    call rfftn(rr, [3, 3], [0], spec, stat)
    if (stat == 0) call fail('rfftn shape mismatch')
    call hartley(xr, h, stat, std_dev=sd)
    if (stat /= RM_INVALID_INPUT) call fail('hartley std_dev without out_std_dev')
  end subroutine test_new_transforms

  subroutine test_errors()
    complex(dp) :: x(4), out(4), small(2)
    real(dp) :: r(4), o(4), f(3)
    character(len=200) :: msg
    integer :: stat, n
    x = (1.0_dp, 0.0_dp)
    call fft(x, small, stat, msg=msg)
    if (stat /= RM_LENGTH) call fail('length mismatch status')
    if (index(msg, 'out') == 0) call fail('error message names the argument: ' // trim(msg))
    call fft(x, out, stat, norm=9, msg=msg)
    if (stat /= RM_INVALID_INPUT .or. index(msg, 'norm') == 0) call fail('bad norm')
    call fft(x, out, stat, direction=7)
    if (stat /= RM_INVALID_INPUT) call fail('bad direction')
    block
      real(dp) :: var(3, 4)
      call fft(x, out, stat, std_dev=cmplx(-1.0_dp, 0.0_dp, dp) * [1, 1, 1, 1], variance=var, msg=msg)
      if (stat /= RM_INVALID_INPUT .or. index(msg, 'std_dev') == 0) call fail('negative std_dev: ' // trim(msg))
    end block
    call fftn(x, [3], [0], out, stat, msg=msg)
    if (stat /= RM_LENGTH) call fail('fftn shape mismatch')
    call fftn(x, [4], [5], out, stat)
    if (stat /= RM_INVALID_INPUT) call fail('fftn axis out of range')
    call real_transform(r, o, 99, stat)
    if (stat /= RM_INVALID_INPUT) call fail('bad kind')
    call rfftfreq(8, 1.0_dp, f, stat)
    if (stat /= RM_LENGTH) call fail('rfftfreq length')
    call fftfreq(0.0_dp, o, stat)
    if (stat /= RM_INVALID_INPUT) call fail('zero spacing')
    call next_fast_len(huge(n), n, stat)
    call polar((0.0_dp, 0.0_dp), [0.0_dp, 0.0_dp, 0.0_dp], o, stat)
    if (stat /= RM_INVALID_INPUT) call fail('polar of zero')
    call fft_batch(x, [0, 9], out, stat)
    if (stat == 0) call fail('bad offsets')
    r = 0.0_dp
  end subroutine test_errors

  ! The single-precision C function is reachable through the raw module.
  subroutine test_single_precision()
    complex(c_float_complex) :: x(4), out(4), scratch(8)
    type(rm_detail) :: d
    integer(c_int32_t) :: rc
    x = [(1, 0), (2, 0), (3, 0), (4, 0)]
    rc = rm_spectralcore_fft_f32(x, 4_c_size_t, 0_c_int32_t, 0_c_int32_t, out, 4_c_size_t, scratch, &
      rm_spectralcore_fft_scratch_len(4_c_size_t), d)
    if (rc /= 0 .or. abs(real(out(1)) - 10.0) > 1.0e-5) call fail('fft_f32')
  end subroutine test_single_precision

end program check
