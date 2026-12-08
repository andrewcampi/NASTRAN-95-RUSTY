      PROGRAM CSUMDR
C     Auto-generated bit-exact parity driver for CSUMM (Rusty Etch).
      DOUBLE PRECISION A_D1
      DOUBLE PRECISION A_D2
      INTEGER A_ID1
      DOUBLE PRECISION A_D3
      DOUBLE PRECISION A_D4
      INTEGER A_ID2
      DOUBLE PRECISION A_D5
      DOUBLE PRECISION A_D6
      INTEGER A_ID5
      INTEGER IDX_K, RET_ALT
C     ---- CASE 1 ----
      A_D1 = 1.500000D0
      A_D2 = -1.500000D0
      A_ID1 = 2
      A_D3 = 0.500000D0
      A_D4 = 3.000000D0
      A_ID2 = 4
      A_D5 = 3.250000D0
      A_D6 = -0.250000D0
      A_ID5 = 3
      CALL CSUMM(A_D1, A_D2, A_ID1, A_D3, A_D4, A_ID2, A_D5, A_D6, A_ID5)
      WRITE (6, 900) 1
      WRITE (6, 916) 'D1', 1, A_D1
      WRITE (6, 916) 'D2', 1, A_D2
      WRITE (6, 908) 'ID1', 1, A_ID1
      WRITE (6, 916) 'D3', 1, A_D3
      WRITE (6, 916) 'D4', 1, A_D4
      WRITE (6, 908) 'ID2', 1, A_ID2
      WRITE (6, 916) 'D5', 1, A_D5
      WRITE (6, 916) 'D6', 1, A_D6
      WRITE (6, 908) 'ID5', 1, A_ID5
C     ---- CASE 2 ----
      A_D1 = 2.250000D0
      A_D2 = 2.750000D0
      A_ID1 = 0
      A_D3 = -1.250000D0
      A_D4 = 1.000000D0
      A_ID2 = 0
      A_D5 = -2.250000D0
      A_D6 = 3.500000D0
      A_ID5 = 0
      CALL CSUMM(A_D1, A_D2, A_ID1, A_D3, A_D4, A_ID2, A_D5, A_D6, A_ID5)
      WRITE (6, 900) 2
      WRITE (6, 916) 'D1', 1, A_D1
      WRITE (6, 916) 'D2', 1, A_D2
      WRITE (6, 908) 'ID1', 1, A_ID1
      WRITE (6, 916) 'D3', 1, A_D3
      WRITE (6, 916) 'D4', 1, A_D4
      WRITE (6, 908) 'ID2', 1, A_ID2
      WRITE (6, 916) 'D5', 1, A_D5
      WRITE (6, 916) 'D6', 1, A_D6
      WRITE (6, 908) 'ID5', 1, A_ID5
C     ---- CASE 3 ----
      A_D1 = -2.500000D0
      A_D2 = 0.500000D0
      A_ID1 = -1
      A_D3 = 3.500000D0
      A_D4 = -1.000000D0
      A_ID2 = -3
      A_D5 = -3.250000D0
      A_D6 = 2.000000D0
      A_ID5 = -3
      CALL CSUMM(A_D1, A_D2, A_ID1, A_D3, A_D4, A_ID2, A_D5, A_D6, A_ID5)
      WRITE (6, 900) 3
      WRITE (6, 916) 'D1', 1, A_D1
      WRITE (6, 916) 'D2', 1, A_D2
      WRITE (6, 908) 'ID1', 1, A_ID1
      WRITE (6, 916) 'D3', 1, A_D3
      WRITE (6, 916) 'D4', 1, A_D4
      WRITE (6, 908) 'ID2', 1, A_ID2
      WRITE (6, 916) 'D5', 1, A_D5
      WRITE (6, 916) 'D6', 1, A_D6
      WRITE (6, 908) 'ID5', 1, A_ID5
      STOP
  900 FORMAT ('CASE ', I2)
  901 FORMAT ('  ', A6, '(', I4, ')=', L1)
  905 FORMAT ('  ', A6, '(', I4, ')=[', A, ']')
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
  928 FORMAT ('  ', A6, '(', I4, ')=', Z8.8, ',', Z8.8)
  936 FORMAT ('  ', A6, '(', I4, ')=', Z16.16, ',', Z16.16)
      END
