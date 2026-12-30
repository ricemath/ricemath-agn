! ricemath_agn: the functions of the ricemath-agn library for Fortran.
! The raw C interface is in the module ricemath_agn_c.
module ricemath_agn
  use ricemath_agn_c, only: rm_agn_class_star_forming, rm_agn_class_composite, rm_agn_class_seyfert, &
                            rm_agn_class_liner, rm_agn_class_ambiguous, rm_agn_class_none, &
                            rm_agn_line_halpha, rm_agn_line_hbeta, rm_agn_line_mgii, rm_agn_line_civ, &
                            rm_agn_width_fwhm, rm_agn_width_line_dispersion, &
                            rm_agn_band_5100, rm_agn_band_3000, rm_agn_band_1350, &
                            rm_agn_doublet_sii, rm_agn_doublet_oii, &
                            rm_agn_gas_line_hbeta, rm_agn_gas_line_halpha, rm_agn_gas_line_oiii5007
  use ricemath_agn_core
  use ricemath_agn_functions
  implicit none
  public
end module ricemath_agn
