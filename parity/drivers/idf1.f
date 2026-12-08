      PROGRAM IDF1DR
C     Auto-generated bit-exact parity driver for IDF1 (Rusty Etch).
      REAL A_EE
      REAL A_E2
      REAL A_ETA01
      REAL A_ZET01
      REAL A_ARE
      REAL A_AIM
      REAL A_BRE
      REAL A_BIM
      REAL A_CRE
      REAL A_CIM
      REAL A_R1SQX
      REAL A_XIIJR
      REAL A_XIIJI
      INTEGER IDX_K, RET_ALT
C     ---- CASE 1 ----
      A_EE = -0.750000E0
      A_E2 = -2.000000E0
      A_ETA01 = -2.250000E0
      A_ZET01 = 0.750000E0
      A_ARE = 3.250000E0
      A_AIM = -2.250000E0
      A_BRE = -1.500000E0
      A_BIM = -2.750000E0
      A_CRE = 3.250000E0
      A_CIM = 1.250000E0
      A_R1SQX = 3.500000E0
      A_XIIJR = 1.250000E0
      A_XIIJI = 0.750000E0
      CALL IDF1(A_EE, A_E2, A_ETA01, A_ZET01, A_ARE, A_AIM, A_BRE, A_BIM, A_CRE, A_CIM, A_R1SQX, A_XIIJR, A_XIIJI)
      WRITE (6, 900) 1
      WRITE (6, 908) 'XIIJR', 1, A_XIIJR
      WRITE (6, 908) 'XIIJI', 1, A_XIIJI
C     ---- CASE 2 ----
      A_EE = 0.500000E0
      A_E2 = 3.500000E0
      A_ETA01 = -2.750000E0
      A_ZET01 = 3.750000E0
      A_ARE = -1.250000E0
      A_AIM = -3.500000E0
      A_BRE = -0.750000E0
      A_BIM = 3.000000E0
      A_CRE = 2.250000E0
      A_CIM = 1.000000E0
      A_R1SQX = -2.750000E0
      A_XIIJR = -2.500000E0
      A_XIIJI = 1.000000E0
      CALL IDF1(A_EE, A_E2, A_ETA01, A_ZET01, A_ARE, A_AIM, A_BRE, A_BIM, A_CRE, A_CIM, A_R1SQX, A_XIIJR, A_XIIJI)
      WRITE (6, 900) 2
      WRITE (6, 908) 'XIIJR', 1, A_XIIJR
      WRITE (6, 908) 'XIIJI', 1, A_XIIJI
C     ---- CASE 3 ----
      A_EE = -2.500000E0
      A_E2 = -1.750000E0
      A_ETA01 = -0.750000E0
      A_ZET01 = 0.250000E0
      A_ARE = -1.750000E0
      A_AIM = -2.750000E0
      A_BRE = -2.000000E0
      A_BIM = 3.250000E0
      A_CRE = -0.500000E0
      A_CIM = 1.500000E0
      A_R1SQX = -1.250000E0
      A_XIIJR = 2.750000E0
      A_XIIJI = 3.500000E0
      CALL IDF1(A_EE, A_E2, A_ETA01, A_ZET01, A_ARE, A_AIM, A_BRE, A_BIM, A_CRE, A_CIM, A_R1SQX, A_XIIJR, A_XIIJI)
      WRITE (6, 900) 3
      WRITE (6, 908) 'XIIJR', 1, A_XIIJR
      WRITE (6, 908) 'XIIJI', 1, A_XIIJI
      STOP
  900 FORMAT ('CASE ', I2)
  901 FORMAT ('  ', A6, '(', I4, ')=', L1)
  905 FORMAT ('  ', A6, '(', I4, ')=[', A, ']')
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
  928 FORMAT ('  ', A6, '(', I4, ')=', Z8.8, ',', Z8.8)
  936 FORMAT ('  ', A6, '(', I4, ')=', Z16.16, ',', Z16.16)
      END
