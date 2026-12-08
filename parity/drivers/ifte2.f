      PROGRAM IFTEDR
C     Auto-generated bit-exact parity driver for IFTE2 (Rusty Etch).
      REAL A_THA
      REAL A_RP
      REAL A_CP
      INTEGER IDX_K, RET_ALT
C     ---- CASE 1 ----
      A_THA = 0.500000E0
      A_RP = 3.750000E0
      A_CP = 3.250000E0
      CALL IFTE2(A_THA, A_RP, A_CP)
      WRITE (6, 900) 1
      WRITE (6, 908) 'RP', 1, A_RP
      WRITE (6, 908) 'CP', 1, A_CP
C     ---- CASE 2 ----
      A_THA = -0.500000E0
      A_RP = -3.500000E0
      A_CP = 3.500000E0
      CALL IFTE2(A_THA, A_RP, A_CP)
      WRITE (6, 900) 2
      WRITE (6, 908) 'RP', 1, A_RP
      WRITE (6, 908) 'CP', 1, A_CP
C     ---- CASE 3 ----
      A_THA = -0.250000E0
      A_RP = 3.250000E0
      A_CP = 3.000000E0
      CALL IFTE2(A_THA, A_RP, A_CP)
      WRITE (6, 900) 3
      WRITE (6, 908) 'RP', 1, A_RP
      WRITE (6, 908) 'CP', 1, A_CP
      STOP
  900 FORMAT ('CASE ', I2)
  901 FORMAT ('  ', A6, '(', I4, ')=', L1)
  905 FORMAT ('  ', A6, '(', I4, ')=[', A, ']')
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
  928 FORMAT ('  ', A6, '(', I4, ')=', Z8.8, ',', Z8.8)
  936 FORMAT ('  ', A6, '(', I4, ')=', Z16.16, ',', Z16.16)
      END
