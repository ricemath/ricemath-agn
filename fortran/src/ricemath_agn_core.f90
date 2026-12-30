! Types, error reports and settings of ricemath_agn. The functions of the library are in
! ricemath_agn_functions (generated); the module ricemath_agn gives all of them.
module ricemath_agn_core
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic, only: ieee_value, ieee_quiet_nan
  use ricemath_agn_c
  implicit none
  private

  public :: measured, uncertain, budget, settings_t
  public :: settings_pointer, to_c, from_c, nan_value, report, report_text
  public :: bad_uncertain, bad_budget, to_uncertain, to_budget, error_kind_name
  public :: settings_init, settings_get, settings_set, settings_set_fraction, settings_set_named
  public :: settings_apply_yaml, settings_apply_env_text, settings_apply_env_var, settings_to_yaml
  public :: settings_fingerprint, settings_validate, settings_info_count, settings_info
  public :: settings_from_file, settings_from_env, set_default_settings, get_default_settings

  !> A number with its standard deviation (0 for an exact number).
  type :: measured
    real(c_double) :: value = 0.0_c_double
    real(c_double) :: std_dev = 0.0_c_double
  end type measured

  !> An uncertain result. warning_kind is 0 (none), 1 (near limit) or 2 (outside calibration).
  type :: uncertain
    real(c_double) :: value = 0.0_c_double
    real(c_double) :: std_dev = 0.0_c_double
    integer :: warning_kind = 0
    character(len=64) :: warning_input = ''
  end type uncertain

  !> The three parts of an uncertainty and their total.
  type :: budget
    real(c_double) :: value = 0.0_c_double
    real(c_double) :: from_inputs = 0.0_c_double
    real(c_double) :: from_settings = 0.0_c_double
    real(c_double) :: scatter = 0.0_c_double
    real(c_double) :: total = 0.0_c_double
    integer :: warning_kind = 0
    character(len=64) :: warning_input = ''
  end type budget

  !> A block of settings. An unset block holds the settings of the module default.
  type :: settings_t
    integer(c_int64_t), allocatable :: block(:)
  end type settings_t

  type(settings_t), target, save :: default_settings
  type(c_ptr), bind(C, name='environ') :: environ_ptr

contains

  function nan_value() result(x)
    real(c_double) :: x
    x = ieee_value(1.0_c_double, ieee_quiet_nan)
  end function nan_value

  function to_c(s) result(a)
    character(len=*), intent(in) :: s
    character(kind=c_char), allocatable :: a(:)
    integer :: i
    allocate(a(len(s) + 1))
    do i = 1, len(s)
      a(i) = s(i:i)
    end do
    a(len(s) + 1) = c_null_char
  end function to_c

  function from_c(p, n) result(s)
    type(c_ptr), intent(in) :: p
    integer(c_size_t), intent(in) :: n
    character(len=:), allocatable :: s
    character(kind=c_char), pointer :: a(:)
    integer :: i
    if (.not. c_associated(p) .or. n == 0) then
      s = ''
      return
    end if
    call c_f_pointer(p, a, [int(n)])
    allocate(character(len=int(n)) :: s)
    do i = 1, int(n)
      s(i:i) = a(i)
    end do
  end function from_c

  function error_kind_name(code) result(name)
    integer, intent(in) :: code
    character(len=:), allocatable :: name
    name = rm_agn_status_name(int(code, c_int32_t))
  end function error_kind_name

  subroutine report_text(code, argument, reason, stat, errmsg)
    integer(c_int32_t), intent(in) :: code
    character(len=*), intent(in) :: argument, reason
    integer, intent(out), optional :: stat
    character(len=*), intent(out), optional :: errmsg
    if (present(stat)) stat = int(code)
    if (present(errmsg)) then
      if (code == 0) then
        errmsg = ''
      else
        errmsg = error_kind_name(int(code)) // ': ' // argument // ' (' // reason // ')'
      end if
    end if
  end subroutine report_text

  subroutine report(code, det, stat, errmsg)
    integer(c_int32_t), intent(in) :: code
    type(rm_agn_detail), intent(in) :: det
    integer, intent(out), optional :: stat
    character(len=*), intent(out), optional :: errmsg
    if (code == 0) then
      call report_text(0_c_int32_t, '', '', stat, errmsg)
    else
      call report_text(code, from_c(det%argument, det%argument_len), from_c(det%reason, det%reason_len), &
                       stat, errmsg)
    end if
  end subroutine report

  function bad_uncertain() result(u)
    type(uncertain) :: u
    u%value = nan_value()
    u%std_dev = nan_value()
  end function bad_uncertain

  function bad_budget() result(b)
    type(budget) :: b
    b%value = nan_value()
    b%from_inputs = nan_value()
    b%from_settings = nan_value()
    b%scatter = nan_value()
    b%total = nan_value()
  end function bad_budget

  function to_uncertain(c) result(u)
    type(rm_agn_uncertain), intent(in) :: c
    type(uncertain) :: u
    u%value = c%value
    u%std_dev = c%std_dev
    u%warning_kind = int(c%warning_kind)
    u%warning_input = from_c(c%warning_input, c%warning_input_len)
  end function to_uncertain

  function to_budget(c) result(b)
    type(rm_agn_budget), intent(in) :: c
    type(budget) :: b
    b%value = c%value
    b%from_inputs = c%from_inputs
    b%from_settings = c%from_settings
    b%scatter = c%scatter
    b%total = c%total
    b%warning_kind = int(c%warning_kind)
    b%warning_input = from_c(c%warning_input, c%warning_input_len)
  end function to_budget

  subroutine ensure(s)
    type(settings_t), intent(inout), target :: s
    type(rm_agn_detail), target :: det
    integer(c_size_t), target :: nbytes
    integer(c_int32_t) :: st
    if (allocated(s%block)) return
    st = rm_agn_settings_size(c_loc(nbytes), c_loc(det))
    allocate(s%block((nbytes + 7_c_size_t) / 8_c_size_t))
    s%block = 0_c_int64_t
    st = rm_agn_settings_default(c_loc(s%block), c_loc(det))
  end subroutine ensure

  !> The pointer for a C call: the block of the argument, or of the module default.
  function settings_pointer(settings) result(p)
    type(settings_t), intent(in), optional, target :: settings
    type(c_ptr) :: p
    if (present(settings)) then
      if (allocated(settings%block)) then
        p = c_loc(settings%block)
        return
      end if
    end if
    call ensure(default_settings)
    p = c_loc(default_settings%block)
  end function settings_pointer

  ! covers rm_agn_settings_size
  ! covers rm_agn_settings_align
  ! covers rm_agn_settings_default
  !> Sets the block to the default settings of the library.
  subroutine settings_init(s, stat, errmsg)
    type(settings_t), intent(out), target :: s
    integer, intent(out), optional :: stat
    character(len=*), intent(out), optional :: errmsg
    type(rm_agn_detail), target :: det
    integer(c_size_t), target :: nbytes, align
    integer(c_int32_t) :: st
    st = rm_agn_settings_size(c_loc(nbytes), c_loc(det))
    st = rm_agn_settings_align(c_loc(align), c_loc(det))
    allocate(s%block((nbytes + 7_c_size_t) / 8_c_size_t))
    s%block = 0_c_int64_t
    st = rm_agn_settings_default(c_loc(s%block), c_loc(det))
    call report(st, det, stat, errmsg)
  end subroutine settings_init

  !> Replaces the module default settings (used when a call has no settings argument).
  subroutine set_default_settings(s)
    type(settings_t), intent(in) :: s
    default_settings = s
  end subroutine set_default_settings

  function get_default_settings() result(s)
    type(settings_t) :: s
    call ensure(default_settings)
    s = default_settings
  end function get_default_settings

  ! covers rm_agn_settings_get
  subroutine settings_get(s, key, value, std_dev, stat, errmsg)
    type(settings_t), intent(inout), target :: s
    character(len=*), intent(in) :: key
    real(c_double), intent(out) :: value
    real(c_double), intent(out), optional :: std_dev
    integer, intent(out), optional :: stat
    character(len=*), intent(out), optional :: errmsg
    type(rm_agn_detail), target :: det
    type(rm_agn_measured), target :: m
    character(kind=c_char), allocatable, target :: k(:)
    integer(c_int32_t) :: st
    call ensure(s)
    k = to_c(key)
    st = rm_agn_settings_get(c_loc(s%block), c_loc(k), int(len(key), c_size_t), c_loc(m), c_loc(det))
    call report(st, det, stat, errmsg)
    value = m%value
    if (present(std_dev)) std_dev = m%std_dev
    if (st /= 0) value = nan_value()
  end subroutine settings_get

  ! covers rm_agn_settings_set
  subroutine settings_set(s, key, value, std_dev, stat, errmsg)
    type(settings_t), intent(inout), target :: s
    character(len=*), intent(in) :: key
    real(c_double), intent(in) :: value
    real(c_double), intent(in), optional :: std_dev
    integer, intent(out), optional :: stat
    character(len=*), intent(out), optional :: errmsg
    type(rm_agn_detail), target :: det
    character(kind=c_char), allocatable, target :: k(:)
    real(c_double) :: sd
    integer(c_int32_t) :: st
    call ensure(s)
    sd = 0.0_c_double
    if (present(std_dev)) sd = std_dev
    k = to_c(key)
    st = rm_agn_settings_set(c_loc(s%block), c_loc(k), int(len(key), c_size_t), value, sd, c_loc(det))
    call report(st, det, stat, errmsg)
  end subroutine settings_set

  ! covers rm_agn_settings_set_fraction
  subroutine settings_set_fraction(s, key, num, den, stat, errmsg)
    type(settings_t), intent(inout), target :: s
    character(len=*), intent(in) :: key
    integer(c_int64_t), intent(in) :: num, den
    integer, intent(out), optional :: stat
    character(len=*), intent(out), optional :: errmsg
    type(rm_agn_detail), target :: det
    character(kind=c_char), allocatable, target :: k(:)
    integer(c_int32_t) :: st
    call ensure(s)
    k = to_c(key)
    st = rm_agn_settings_set_fraction(c_loc(s%block), c_loc(k), int(len(key), c_size_t), num, den, c_loc(det))
    call report(st, det, stat, errmsg)
  end subroutine settings_set_fraction

  ! covers rm_agn_settings_set_named
  subroutine settings_set_named(s, key, set_key, stat, errmsg)
    type(settings_t), intent(inout), target :: s
    character(len=*), intent(in) :: key, set_key
    integer, intent(out), optional :: stat
    character(len=*), intent(out), optional :: errmsg
    type(rm_agn_detail), target :: det
    character(kind=c_char), allocatable, target :: k(:), sk(:)
    integer(c_int32_t) :: st
    call ensure(s)
    k = to_c(key)
    sk = to_c(set_key)
    st = rm_agn_settings_set_named(c_loc(s%block), c_loc(k), int(len(key), c_size_t), c_loc(sk), &
                                   int(len(set_key), c_size_t), c_loc(det))
    call report(st, det, stat, errmsg)
  end subroutine settings_set_named

  ! covers rm_agn_settings_apply_yaml
  subroutine settings_apply_yaml(s, text, applied, stat, errmsg)
    type(settings_t), intent(inout), target :: s
    character(len=*), intent(in) :: text
    integer, intent(out), optional :: applied
    integer, intent(out), optional :: stat
    character(len=*), intent(out), optional :: errmsg
    type(rm_agn_detail), target :: det
    character(kind=c_char), allocatable, target :: t(:)
    integer(c_size_t), target :: n
    integer(c_int32_t) :: st
    call ensure(s)
    t = to_c(text)
    n = 0
    st = rm_agn_settings_apply_yaml(c_loc(s%block), c_loc(t), int(len(text), c_size_t), c_loc(n), c_loc(det))
    call report(st, det, stat, errmsg)
    if (present(applied)) applied = int(n)
  end subroutine settings_apply_yaml

  ! covers rm_agn_settings_apply_env_text
  subroutine settings_apply_env_text(s, text, applied, stat, errmsg)
    type(settings_t), intent(inout), target :: s
    character(len=*), intent(in) :: text
    integer, intent(out), optional :: applied
    integer, intent(out), optional :: stat
    character(len=*), intent(out), optional :: errmsg
    type(rm_agn_detail), target :: det
    character(kind=c_char), allocatable, target :: t(:)
    integer(c_size_t), target :: n
    integer(c_int32_t) :: st
    call ensure(s)
    t = to_c(text)
    n = 0
    st = rm_agn_settings_apply_env_text(c_loc(s%block), c_loc(t), int(len(text), c_size_t), c_loc(n), c_loc(det))
    call report(st, det, stat, errmsg)
    if (present(applied)) applied = int(n)
  end subroutine settings_apply_env_text

  ! covers rm_agn_settings_apply_env_var
  subroutine settings_apply_env_var(s, name, value, applied, stat, errmsg)
    type(settings_t), intent(inout), target :: s
    character(len=*), intent(in) :: name, value
    logical, intent(out), optional :: applied
    integer, intent(out), optional :: stat
    character(len=*), intent(out), optional :: errmsg
    type(rm_agn_detail), target :: det
    character(kind=c_char), allocatable, target :: nm(:), vl(:)
    integer(c_int32_t), target :: ap
    integer(c_int32_t) :: st
    call ensure(s)
    nm = to_c(name)
    vl = to_c(value)
    ap = 0
    st = rm_agn_settings_apply_env_var(c_loc(s%block), c_loc(nm), int(len(name), c_size_t), c_loc(vl), &
                                       int(len(value), c_size_t), c_loc(ap), c_loc(det))
    call report(st, det, stat, errmsg)
    if (present(applied)) applied = (ap == 1)
  end subroutine settings_apply_env_var

  !> Applies the variables RICEMATH_AGN_* of the process environment.
  subroutine settings_from_env(s, stat, errmsg)
    type(settings_t), intent(inout), target :: s
    integer, intent(out), optional :: stat
    character(len=*), intent(out), optional :: errmsg
    type(c_ptr), pointer :: env(:)
    character(len=:), allocatable :: entry
    integer :: i, eq, st
    call report_text(0_c_int32_t, '', '', stat, errmsg)
    if (.not. c_associated(environ_ptr)) return
    call c_f_pointer(environ_ptr, env, [100000])
    do i = 1, size(env)
      if (.not. c_associated(env(i))) exit
      entry = c_string_from(env(i))
      if (entry(1:min(len(entry), 13)) /= 'RICEMATH_AGN_') cycle
      eq = index(entry, '=')
      if (eq < 2) cycle
      call settings_apply_env_var(s, entry(1:eq - 1), entry(eq + 1:), stat=st, errmsg=errmsg)
      if (st /= 0) then
        if (present(stat)) stat = st
        return
      end if
    end do
  end subroutine settings_from_env

  function c_string_from(p) result(s)
    type(c_ptr), intent(in) :: p
    character(len=:), allocatable :: s
    character(kind=c_char), pointer :: a(:)
    integer :: n
    call c_f_pointer(p, a, [65536])
    n = 0
    do while (n < 65536)
      if (a(n + 1) == c_null_char) exit
      n = n + 1
    end do
    s = from_c(p, int(n, c_size_t))
  end function c_string_from

  !> Reads a .yml file (section agn) into the settings.
  subroutine settings_from_file(s, path, stat, errmsg)
    type(settings_t), intent(inout), target :: s
    character(len=*), intent(in) :: path
    integer, intent(out), optional :: stat
    character(len=*), intent(out), optional :: errmsg
    character(len=:), allocatable :: text
    integer :: u, ios, size
    open (newunit=u, file=path, access='stream', form='unformatted', status='old', iostat=ios)
    if (ios /= 0) then
      call report_text(rm_agn_config_bad_syntax, 'path', 'the file cannot be opened', stat, errmsg)
      return
    end if
    inquire (unit=u, size=size)
    allocate(character(len=size) :: text)
    read (u, iostat=ios) text
    close (u)
    call settings_apply_yaml(s, text, stat=stat, errmsg=errmsg)
  end subroutine settings_from_file

  ! covers rm_agn_settings_yaml
  subroutine settings_to_yaml(s, text, stat, errmsg)
    type(settings_t), intent(inout), target :: s
    character(len=:), allocatable, intent(out) :: text
    integer, intent(out), optional :: stat
    character(len=*), intent(out), optional :: errmsg
    type(rm_agn_detail), target :: det
    character(kind=c_char), allocatable, target :: buf(:)
    integer(c_size_t), target :: need
    integer(c_int32_t) :: st
    call ensure(s)
    allocate(buf(1))
    need = 0
    st = rm_agn_settings_yaml(c_loc(s%block), c_loc(buf), 1_c_size_t, c_loc(need), c_loc(det))
    if (st == rm_agn_buffer_too_small) then
      deallocate(buf)
      allocate(buf(need))
      st = rm_agn_settings_yaml(c_loc(s%block), c_loc(buf), need, c_loc(need), c_loc(det))
    end if
    call report(st, det, stat, errmsg)
    if (st == 0) then
      text = from_c(c_loc(buf), need - 1_c_size_t)
    else
      text = ''
    end if
  end subroutine settings_to_yaml

  ! covers rm_agn_settings_fingerprint
  function settings_fingerprint(s, stat, errmsg) result(f)
    type(settings_t), intent(inout), target :: s
    integer, intent(out), optional :: stat
    character(len=*), intent(out), optional :: errmsg
    integer(c_int64_t) :: f
    type(rm_agn_detail), target :: det
    integer(c_int64_t), target :: v
    integer(c_int32_t) :: st
    call ensure(s)
    v = 0
    st = rm_agn_settings_fingerprint(c_loc(s%block), c_loc(v), c_loc(det))
    call report(st, det, stat, errmsg)
    f = v
  end function settings_fingerprint

  ! covers rm_agn_settings_validate
  subroutine settings_validate(s, stat, errmsg)
    type(settings_t), intent(inout), target :: s
    integer, intent(out), optional :: stat
    character(len=*), intent(out), optional :: errmsg
    type(rm_agn_detail), target :: det
    integer(c_int32_t) :: st
    call ensure(s)
    st = rm_agn_settings_validate(c_loc(s%block), c_loc(det))
    call report(st, det, stat, errmsg)
  end subroutine settings_validate

  ! covers rm_agn_settings_info_count
  function settings_info_count() result(n)
    integer :: n
    type(rm_agn_detail), target :: det
    integer(c_size_t), target :: c
    integer(c_int32_t) :: st
    c = 0
    st = rm_agn_settings_info_count(c_loc(c), c_loc(det))
    n = int(c)
  end function settings_info_count

  ! covers rm_agn_settings_info
  !> Describes the setting with this index (1 to settings_info_count()).
  subroutine settings_info(index, key, unit, citation, locator, text, exact, stat, errmsg)
    integer, intent(in) :: index
    character(len=:), allocatable, intent(out) :: key, unit, citation, locator, text
    logical, intent(out) :: exact
    integer, intent(out), optional :: stat
    character(len=*), intent(out), optional :: errmsg
    type(rm_agn_detail), target :: det
    type(rm_agn_setting_info), target :: info
    integer(c_int32_t) :: st
    st = rm_agn_settings_info(int(index - 1, c_size_t), c_loc(info), c_loc(det))
    call report(st, det, stat, errmsg)
    key = ''; unit = ''; citation = ''; locator = ''; text = ''; exact = .false.
    if (st /= 0) return
    key = from_c(info%key, info%key_len)
    unit = from_c(info%unit, info%unit_len)
    citation = from_c(info%citation, info%citation_len)
    locator = from_c(info%locator, info%locator_len)
    text = from_c(info%text, info%text_len)
    exact = (info%exact == 1)
  end subroutine settings_info
end module ricemath_agn_core
