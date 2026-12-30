! Replays spec/config_cases.tsv (read in place) and checks the settings calls and the uncertain forms.
program test_settings
  use, intrinsic :: iso_c_binding, only: c_double
  use ricemath_agn
  implicit none
  character(len=2000) :: line
  character(len=:), allocatable :: root
  integer :: u, ios, cases, failures

  cases = 0; failures = 0
  root = data_root()
  open (newunit=u, file=root // '/spec/config_cases.tsv', status='old', action='read', iostat=ios)
  if (ios /= 0) stop 'cannot open spec/config_cases.tsv'
  do
    read (u, '(a)', iostat=ios) line
    if (ios /= 0) exit
    if (line(1:1) == '#' .or. len_trim(line) == 0) cycle
    call one_case(trim(line))
  end do
  close (u)
  print '(a, i0, a, i0, a)', 'config cases: ', cases, ', failures: ', failures, ''
  if (cases < 40 .or. failures /= 0) stop 1
  call forms()
  call calls()

contains

  logical function same(x, y)
    real(c_double), intent(in) :: x, y
    same = abs(x - y) <= 1.0e-12_c_double * abs(y)
  end function same

  function data_root() result(r)
    character(len=:), allocatable :: r
    character(len=1024) :: v
    integer :: n, st
    call get_environment_variable('RICEMATH_ROOT', v, n, st)
    if (st == 0 .and. n > 0) then
      r = v(1:n)
    else
      r = '..'
    end if
  end function data_root

  function unescape(t) result(r)
    character(len=*), intent(in) :: t
    character(len=:), allocatable :: r
    integer :: i
    r = ''
    i = 1
    do while (i <= len(t))
      if (t(i:i) == '\' .and. i < len(t)) then
        select case (t(i + 1:i + 1))
        case ('n'); r = r // char(10); i = i + 2; cycle
        case ('r'); r = r // char(13); i = i + 2; cycle
        case ('t'); r = r // char(9); i = i + 2; cycle
        end select
      end if
      r = r // t(i:i)
      i = i + 1
    end do
  end function unescape

  function squash(t) result(r)
    character(len=*), intent(in) :: t
    character(len=:), allocatable :: r
    integer :: i
    r = ''
    do i = 1, len(t)
      if (t(i:i) /= '_') r = r // achar(iachar(t(i:i)) + merge(32, 0, t(i:i) >= 'A' .and. t(i:i) <= 'Z'))
    end do
  end function squash

  subroutine split(text, cols, n)
    character(len=*), intent(in) :: text
    character(len=:), allocatable, intent(out) :: cols(:)
    integer, intent(out) :: n
    character(len=len(text)) :: tmp(6)
    integer :: a, b
    n = 0
    a = 1
    tmp = ''
    do
      b = index(text(a:), char(9))
      n = n + 1
      if (b == 0 .or. n == 6) then
        tmp(n) = text(a:)
        exit
      end if
      tmp(n) = text(a:a + b - 2)
      a = a + b
    end do
    allocate(character(len=len(text)) :: cols(6))
    cols = tmp
  end subroutine split

  subroutine one_case(text)
    character(len=*), intent(in) :: text
    character(len=:), allocatable :: cols(:), body, expect
    type(settings_t) :: s
    integer :: n, applied, stat
    character(len=300) :: msg
    call split(text, cols, n)
    cases = cases + 1
    call settings_init(s)
    body = unescape(trim(cols(3)))
    expect = trim(cols(4))
    applied = -1
    if (trim(cols(2)) == 'yaml') then
      call settings_apply_yaml(s, body, applied, stat, msg)
    else
      call settings_apply_env_text(s, body, applied, stat, msg)
    end if
    if (expect(1:2) == 'ok') then
      if (stat /= 0 .or. applied /= to_int(expect(4:))) call fail(cols(1), 'ok expected: ' // trim(msg))
    else
      if (stat == 0) then
        call fail(cols(1), 'error expected')
      else if (index(squash(error_kind_name(stat)), squash(expect(7:index(expect, ' ', .true.) - 1))) == 0) then
        call fail(cols(1), 'wrong kind: ' // error_kind_name(stat))
      end if
    end if
    if (n >= 5) call checks(s, trim(cols(1)), trim(cols(5)))
  end subroutine one_case

  function to_int(t) result(i)
    character(len=*), intent(in) :: t
    integer :: i
    read (t, *) i
  end function to_int

  subroutine checks(s, id, text)
    type(settings_t), intent(inout) :: s
    character(len=*), intent(in) :: id, text
    integer :: a, b, eq, sp
    real(c_double) :: want, want_sd, got, got_sd
    integer :: stat
    a = 1
    do while (a <= len(text))
      b = index(text(a:), ';')
      if (b == 0) b = len(text) - a + 2
      eq = index(text(a:a + b - 2), '=')
      sp = index(text(a:a + b - 2), ' ')
      if (eq > 0 .and. sp > eq) then
        read (text(a + eq:a + sp - 2), *) want
        read (text(a + sp:a + b - 2), *) want_sd
        call settings_get(s, text(a:a + eq - 2), got, got_sd, stat)
        if (stat /= 0) then
          call fail(id, 'get failed')
        else if (abs(got - want) > 1.0e-15_c_double * abs(want) .or. &
                 abs(got_sd - want_sd) > 1.0e-15_c_double * abs(want_sd)) then
          call fail(id, 'value differs for ' // text(a:a + eq - 2))
        end if
      end if
      a = a + b
    end do
  end subroutine checks

  subroutine fail(id, why)
    character(len=*), intent(in) :: id, why
    print '(4a)', 'case ', trim(id), ': ', why
    failures = failures + 1
  end subroutine fail

  subroutine forms()
    type(settings_t) :: s
    type(uncertain) :: r
    real(c_double) :: plain, v, sd
    character(len=:), allocatable :: yaml
    integer :: stat
    plain = eddington_ratio(1.0e45_c_double, 1.0e8_c_double)
    r = eddington_ratio(measured(1.0e45_c_double, 0.0_c_double), measured(1.0e8_c_double, 0.0_c_double))
    if (abs(r%value - plain) > 1.0e-12_c_double * plain) stop 'exact input differs from the plain call'
    r = eddington_ratio(measured(1.0e45_c_double, 0.0_c_double), measured(1.0e8_c_double, 1.0e7_c_double), &
                        correlation=reshape([1.0_c_double, 0.0_c_double, 0.0_c_double, 1.0_c_double], [2, 2]))
    if (abs(r%std_dev / r%value - 0.1_c_double) > 1.0e-3_c_double) stop 'wrong spread'
    r = eddington_ratio(measured(1.0e45_c_double, 0.0_c_double), measured(1.0e8_c_double, 1.0e7_c_double), &
                        correlation=reshape([1.0_c_double, 0.0_c_double, 0.0_c_double], [3, 1]), stat=stat)
    if (stat == 0) stop 'a wrong correlation shape was accepted'
    call settings_init(s)
    call settings_set(s, 'constants.speed_of_light', 3.0e8_c_double)
    call settings_get(s, 'constants.speed_of_light', v, sd)
    if (.not. same(v, 3.0e8_c_double)) stop 'set and get differ'
    call settings_to_yaml(s, yaml, stat)
    if (stat /= 0 .or. index(yaml, 'speed_of_light') == 0) stop 'yaml text is wrong'
    if (settings_info_count() < 1) stop 'no setting is described'
    call settings_set(s, 'no.such.key', 1.0_c_double, stat=stat)
    if (stat == 0) stop 'an unknown key was accepted'
    call settings_validate(s, stat)
    print '(a)', 'forms: ok'
  end subroutine forms

  subroutine calls()
    type(settings_t) :: s
    real(c_double) :: a, b, saved
    call settings_init(s)
    call settings_set(s, 'constants.speed_of_light', 2.5e8_c_double)
    a = eddington_ratio(1.0e45_c_double, 1.0e8_c_double, settings=s)
    b = eddington_ratio(1.0e45_c_double, 1.0e8_c_double)
    saved = b
    if (same(a, b)) stop 'the setting does not change the call'
    call set_default_settings(s)
    b = eddington_ratio(1.0e45_c_double, 1.0e8_c_double)
    if (.not. same(b, a)) stop 'the module default is not used'
    call settings_init(s)
    call set_default_settings(s)
    if (.not. same(eddington_ratio(1.0e45_c_double, 1.0e8_c_double), saved)) stop 'the default was not reset'
    print '(a)', 'calls: ok'
  end subroutine calls
end program test_settings
