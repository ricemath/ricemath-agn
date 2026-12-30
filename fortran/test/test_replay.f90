! Replays the reference data of tests/data (read in place) and checks one invalid input for each function.
program test_replay
  use, intrinsic :: iso_c_binding, only: c_double, c_int64_t
  use, intrinsic :: ieee_arithmetic, only: ieee_value, ieee_quiet_nan
  use ricemath_agn_replay
  implicit none
  character(len=:), allocatable :: root
  character(len=1024) :: line
  character(len=60) :: seen(400)
  character(len=4000) :: bad_names
  integer :: count
  integer :: nseen, ifile, u, ios, replayed, failures, rejected

  nseen = 0; replayed = 0; failures = 0; rejected = 0
  root = data_root()
  do ifile = 1, size(replay_files)
    open (newunit=u, file=root // '/tests/data/' // trim(replay_files(ifile)), status='old', action='read', iostat=ios)
    if (ios /= 0) then
      print '(2a)', 'cannot open ', trim(replay_files(ifile))
      stop 1
    end if
    call replay_file(u)
    close (u)
  end do
  print '(a, i0, a, i0, a, i0, a)', 'replayed ', replayed, ' cases; ', rejected, ' of ', nseen, &
    ' functions reject an invalid input'
  if (replayed <= 100) then
    print '(a)', 'too few cases replayed'
    stop 1
  end if
  if (failures /= 0) stop 1
  call invalid_all(bad_names, count)
  print '(a, i0, a)', 'invalid input: ', count, ' functions called'
  if (count < 36 .or. len_trim(bad_names) > 0) then
    print '(2a)', 'no error for the invalid input:', trim(bad_names)
    stop 1
  end if
  if (rejected /= nseen) then
    print '(a)', 'a function accepted the invalid input'
    stop 1
  end if

contains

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

  subroutine fields(text, cols, n)
    character(len=*), intent(in) :: text
    character(len=300), intent(out) :: cols(12)
    integer, intent(out) :: n
    integer :: a, b
    n = 0
    a = 1
    do
      b = index(text(a:), char(9))
      n = n + 1
      if (n > 12) then
        n = 12
        return
      end if
      if (b == 0) then
        cols(n) = text(a:)
        return
      end if
      cols(n) = text(a:a + b - 2)
      a = a + b
    end do
  end subroutine fields

  subroutine replay_file(unit)
    integer, intent(in) :: unit
    character(len=300) :: cols(12)
    integer :: n, i, fcol, acol, scol
    read (unit, '(a)', iostat=ios) line
    call fields(trim(line), cols, n)
    fcol = 0; acol = 0; scol = 0
    do i = 1, n
      select case (trim(cols(i)))
      case ('function'); fcol = i
      case ('inputs', 'args', 'arguments'); acol = i
      case ('set'); scol = i
      end select
    end do
    if (fcol == 0 .or. acol == 0) return
    do
      read (unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      call fields(trim(line), cols, n)
      if (n < max(fcol, acol)) cycle
      if (scol > 0 .and. scol <= n) then
        call one_case(trim(cols(fcol)), trim(cols(acol)), trim(cols(scol)))
      else
        call one_case(trim(cols(fcol)), trim(cols(acol)), '-')
      end if
    end do
  end subroutine replay_file

  subroutine one_case(name, args_text, key)
    character(len=*), intent(in) :: name, args_text, key
    real(c_double) :: args(8), got, want, bad(8)
    integer :: n, a, b, ios2, st_got, st_want, i
    character(len=200) :: msg
    logical :: handled, known
    n = 0
    a = 1
    do
      b = index(args_text(a:), ';')
      n = n + 1
      if (n > 8) return
      if (b == 0) then
        read (args_text(a:), *, iostat=ios2) args(n)
        if (ios2 /= 0) return
        exit
      end if
      read (args_text(a:a + b - 2), *, iostat=ios2) args(n)
      if (ios2 /= 0) return
      a = a + b
    end do
    call replay_call(name, key, args(1:n), n, got, want, st_got, st_want, msg, handled)
    if (.not. handled) return
    replayed = replayed + 1
    if (st_got /= st_want) then
      print '(2a)', 'status differs: ', name
      failures = failures + 1
    else if (st_want == 0) then
      if (transfer(got, 0_c_int64_t) /= transfer(want, 0_c_int64_t)) then
        print '(2a)', 'value differs: ', name
        failures = failures + 1
      end if
    end if
    known = .false.
    do i = 1, nseen
      if (trim(seen(i)) == name) known = .true.
    end do
    if (.not. known .and. nseen < size(seen)) then
      nseen = nseen + 1
      seen(nseen) = name
      bad = ieee_value(1.0_c_double, ieee_quiet_nan)
      call replay_call(name, key, bad(1:n), n, got, want, st_got, st_want, msg, handled)
      if (st_got /= 0 .and. len_trim(msg) > 0) then
        rejected = rejected + 1
      else
        print '(2a)', 'no error for the invalid input: ', name
      end if
    end if
  end subroutine one_case
end program test_replay
