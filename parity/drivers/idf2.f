      PROGRAM IDF2DR
C     Auto-generated bit-exact parity driver for IDF2 (Rusty Etch).
      REAL A_EE
      REAL A_E2
      REAL A_ETA01
      REAL A_ZET01
      REAL A_A2R
      REAL A_A2I
      REAL A_B2R
      REAL A_B2I
      REAL A_C2R
      REAL A_C2I
      REAL A_R1SQX
      REAL A_DIIJR
      REAL A_DIIJI
      INTEGER IDX_K, RET_ALT
C     ---- CASE 1 ----
      A_EE = -0.250000E0
      A_E2 = 1.000000E0
      A_ETA01 = -0.250000E0
      A_ZET01 = 0.250000E0
      A_A2R = 1.000000E0
      A_A2I = 0.250000E0
      A_B2R = 0.750000E0
      A_B2I = -1.500000E0
      A_C2R = -3.500000E0
      A_C2I = -1.250000E0
      A_R1SQX = 0.250000E0
      A_DIIJR = 1.500000E0
      A_DIIJI = 3.750000E0
      CALL IDF2(A_EE, A_E2, A_ETA01, A_ZET01, A_A2R, A_A2I, A_B2R, A_B2I, A_C2R, A_C2I, A_R1SQX, A_DIIJR, A_DIIJI)
      WRITE (6, 900) 1
      WRITE (6, 908) 'DIIJR', 1, A_DIIJR
      WRITE (6, 908) 'DIIJI', 1, A_DIIJI
C     ---- CASE 2 ----
      A_EE = -2.250000E0
      A_E2 = 1.500000E0
      A_ETA01 = 1.750000E0
      A_ZET01 = -1.250000E0
      A_A2R = 2.000000E0
      A_A2I = -1.750000E0
      A_B2R = -2.750000E0
      A_B2I = 2.500000E0
      A_C2R = -3.500000E0
      A_C2I = -2.250000E0
      A_R1SQX = -0.250000E0
      A_DIIJR = -0.500000E0
      A_DIIJI = 0.000000E0
      CALL IDF2(A_EE, A_E2, A_ETA01, A_ZET01, A_A2R, A_A2I, A_B2R, A_B2I, A_C2R, A_C2I, A_R1SQX, A_DIIJR, A_DIIJI)
      WRITE (6, 900) 2
      WRITE (6, 908) 'DIIJR', 1, A_DIIJR
      WRITE (6, 908) 'DIIJI', 1, A_DIIJI
C     ---- CASE 3 ----
      A_EE = 2.250000E0
      A_E2 = -1.750000E0
      A_ETA01 = 3.000000E0
      A_ZET01 = 2.250000E0
      A_A2R = -0.250000E0
      A_A2I = -1.500000E0
      A_B2R = -1.500000E0
      A_B2I = 3.000000E0
      A_C2R = -3.750000E0
      A_C2I = 2.000000E0
      A_R1SQX = -0.250000E0
      A_DIIJR = -3.250000E0
      A_DIIJI = -1.000000E0
      CALL IDF2(A_EE, A_E2, A_ETA01, A_ZET01, A_A2R, A_A2I, A_B2R, A_B2I, A_C2R, A_C2I, A_R1SQX, A_DIIJR, A_DIIJI)
      WRITE (6, 900) 3
      WRITE (6, 908) 'DIIJR', 1, A_DIIJR
      WRITE (6, 908) 'DIIJI', 1, A_DIIJI
      STOP
  900 FORMAT ('CASE ', I2)
  901 FORMAT ('  ', A6, '(', I4, ')=', L1)
  905 FORMAT ('  ', A6, '(', I4, ')=[', A, ']')
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
  928 FORMAT ('  ', A6, '(', I4, ')=', Z8.8, ',', Z8.8)
  936 FORMAT ('  ', A6, '(', I4, ')=', Z16.16, ',', Z16.16)
      END
