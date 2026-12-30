program example
  use, intrinsic :: iso_c_binding, only: c_double
  use ricemath_agn
  implicit none
  real(c_double) :: ratio
  type(uncertain) :: spread
  integer :: stat
  character(len=120) :: message

  ! The plain call: Eddington ratio of 1e45 erg/s and 1e8 solar masses.
  ratio = eddington_ratio(1.0e45_c_double, 1.0e8_c_double)
  print '(a, es12.5)', 'eddington_ratio = ', ratio

  ! The same call with a mass of 1e8 +/- 1e7 solar masses.
  spread = eddington_ratio(measured(1.0e45_c_double, 0.0_c_double), measured(1.0e8_c_double, 1.0e7_c_double))
  print '(a, f6.3)', 'relative spread = ', spread%std_dev / spread%value

  ! An input that the library refuses: the process goes on and stat tells the reason.
  ratio = eddington_ratio(-1.0e45_c_double, 1.0e8_c_double, stat=stat, errmsg=message)
  print '(a, i0)', 'stat = ', stat
  print '(a)', trim(message)
end program example
