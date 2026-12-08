      PROGRAM LOGLDR
C     Auto-generated bit-exact parity driver for LOGLOG (Rusty Etch).
      REAL A_A
      REAL A_B
      REAL A_C
      REAL A_D
      REAL A_E
      REAL A_F
      INTEGER IDX_K, RET_ALT
C     ---- CASE 1 ----
      A_A = -0.250000E0
      A_B = 3.750000E0
      A_C = -3.250000E0
      A_D = 1.750000E0
      A_E = -2.250000E0
      A_F = 1.250000E0
      CALL LOGLOG(A_A, A_B, A_C, A_D, A_E, A_F)
      WRITE (6, 900) 1
      WRITE (6, 908) 'F', 1, A_F
C     ---- CASE 2 ----
      A_A = 2.250000E0
      A_B = 0.250000E0
      A_C = -0.750000E0
      A_D = 1.250000E0
      A_E = 3.500000E0
      A_F = 3.000000E0
      CALL LOGLOG(A_A, A_B, A_C, A_D, A_E, A_F)
      WRITE (6, 900) 2
      WRITE (6, 908) 'F', 1, A_F
C     ---- CASE 3 ----
      A_A = 2.750000E0
      A_B = 3.000000E0
      A_C = 0.500000E0
      A_D = -1.500000E0
      A_E = -0.500000E0
      A_F = -2.250000E0
      CALL LOGLOG(A_A, A_B, A_C, A_D, A_E, A_F)
      WRITE (6, 900) 3
      WRITE (6, 908) 'F', 1, A_F
      STOP
  900 FORMAT ('CASE ', I2)
  901 FORMAT ('  ', A6, '(', I4, ')=', L1)
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
      END
