      PROGRAM SNPDDR
C     Auto-generated bit-exact parity driver for SNPDF (Rusty Etch).
      REAL A_SL
      REAL A_CL
      REAL A_TL
      REAL A_SGS
      REAL A_CGS
      REAL A_SGR
      REAL A_CGR
      REAL A_X0
      REAL A_Y0
      REAL A_Z0
      REAL A_EE
      REAL A_DIJ
      REAL A_BETA
      REAL A_CV
      INTEGER IDX_K, RET_ALT
C     ---- CASE 1 ----
      A_SL = -3.500000E0
      A_CL = 3.000000E0
      A_TL = -0.250000E0
      A_SGS = -1.250000E0
      A_CGS = -0.250000E0
      A_SGR = -2.000000E0
      A_CGR = -0.250000E0
      A_X0 = 2.000000E0
      A_Y0 = -1.250000E0
      A_Z0 = 1.250000E0
      A_EE = 2.750000E0
      A_DIJ = -3.250000E0
      A_BETA = -2.000000E0
      A_CV = 3.750000E0
      CALL SNPDF(A_SL, A_CL, A_TL, A_SGS, A_CGS, A_SGR, A_CGR, A_X0, A_Y0, A_Z0, A_EE, A_DIJ, A_BETA, A_CV)
      WRITE (6, 900) 1
      WRITE (6, 908) 'DIJ', 1, A_DIJ
C     ---- CASE 2 ----
      A_SL = 0.000000E0
      A_CL = 2.750000E0
      A_TL = -1.500000E0
      A_SGS = -0.750000E0
      A_CGS = 0.250000E0
      A_SGR = -3.500000E0
      A_CGR = 3.000000E0
      A_X0 = -2.250000E0
      A_Y0 = 1.000000E0
      A_Z0 = -2.500000E0
      A_EE = -3.250000E0
      A_DIJ = 1.000000E0
      A_BETA = -1.750000E0
      A_CV = 3.000000E0
      CALL SNPDF(A_SL, A_CL, A_TL, A_SGS, A_CGS, A_SGR, A_CGR, A_X0, A_Y0, A_Z0, A_EE, A_DIJ, A_BETA, A_CV)
      WRITE (6, 900) 2
      WRITE (6, 908) 'DIJ', 1, A_DIJ
C     ---- CASE 3 ----
      A_SL = -0.500000E0
      A_CL = -2.750000E0
      A_TL = 2.250000E0
      A_SGS = -1.000000E0
      A_CGS = 3.250000E0
      A_SGR = -0.250000E0
      A_CGR = 1.750000E0
      A_X0 = 1.750000E0
      A_Y0 = -1.000000E0
      A_Z0 = -2.250000E0
      A_EE = 2.000000E0
      A_DIJ = -1.000000E0
      A_BETA = 0.750000E0
      A_CV = 2.500000E0
      CALL SNPDF(A_SL, A_CL, A_TL, A_SGS, A_CGS, A_SGR, A_CGR, A_X0, A_Y0, A_Z0, A_EE, A_DIJ, A_BETA, A_CV)
      WRITE (6, 900) 3
      WRITE (6, 908) 'DIJ', 1, A_DIJ
      STOP
  900 FORMAT ('CASE ', I2)
  901 FORMAT ('  ', A6, '(', I4, ')=', L1)
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
      END
