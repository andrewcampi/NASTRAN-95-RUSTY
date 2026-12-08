      PROGRAM DAXBDR
C     Auto-generated bit-exact parity driver for DAXB (Rusty Etch).
      DOUBLE PRECISION A_A(3)
      DOUBLE PRECISION A_B(3)
      DOUBLE PRECISION A_C(3)
      INTEGER IDX_K
C     ---- CASE 1 ----
      DO 101 IDX_K = 1, 3
         A_A(IDX_K) = 0.0D0
  101 CONTINUE
      A_A(1) = 3.750000D0
      A_A(2) = -2.500000D0
      A_A(3) = -3.750000D0
      DO 102 IDX_K = 1, 3
         A_B(IDX_K) = 0.0D0
  102 CONTINUE
      A_B(1) = -1.250000D0
      A_B(2) = 1.750000D0
      A_B(3) = -1.000000D0
      DO 103 IDX_K = 1, 3
         A_C(IDX_K) = 0.0D0
  103 CONTINUE
      A_C(1) = -1.250000D0
      A_C(2) = 3.500000D0
      A_C(3) = 2.250000D0
      CALL DAXB(A_A, A_B, A_C)
      WRITE (6, 900) 1
      WRITE (6, 916) 'C', 1, A_C(1)
      WRITE (6, 916) 'C', 2, A_C(2)
      WRITE (6, 916) 'C', 3, A_C(3)
C     ---- CASE 2 ----
      DO 104 IDX_K = 1, 3
         A_A(IDX_K) = 0.0D0
  104 CONTINUE
      A_A(1) = 0.000000D0
      A_A(2) = 0.000000D0
      A_A(3) = 0.000000D0
      DO 105 IDX_K = 1, 3
         A_B(IDX_K) = 0.0D0
  105 CONTINUE
      A_B(1) = 0.000000D0
      A_B(2) = 0.000000D0
      A_B(3) = 0.000000D0
      DO 106 IDX_K = 1, 3
         A_C(IDX_K) = 0.0D0
  106 CONTINUE
      A_C(1) = 0.000000D0
      A_C(2) = 0.000000D0
      A_C(3) = 0.000000D0
      CALL DAXB(A_A, A_B, A_C)
      WRITE (6, 900) 2
      WRITE (6, 916) 'C', 1, A_C(1)
      WRITE (6, 916) 'C', 2, A_C(2)
      WRITE (6, 916) 'C', 3, A_C(3)
C     ---- CASE 3 ----
      DO 107 IDX_K = 1, 3
         A_A(IDX_K) = 0.0D0
  107 CONTINUE
      A_A(1) = 2.000000D0
      A_A(2) = -2.000000D0
      A_A(3) = 1.000000D0
      DO 108 IDX_K = 1, 3
         A_B(IDX_K) = 0.0D0
  108 CONTINUE
      A_B(1) = 2.000000D0
      A_B(2) = 0.250000D0
      A_B(3) = 0.500000D0
      DO 109 IDX_K = 1, 3
         A_C(IDX_K) = 0.0D0
  109 CONTINUE
      A_C(1) = -2.750000D0
      A_C(2) = 1.500000D0
      A_C(3) = 0.250000D0
      CALL DAXB(A_A, A_B, A_C)
      WRITE (6, 900) 3
      WRITE (6, 916) 'C', 1, A_C(1)
      WRITE (6, 916) 'C', 2, A_C(2)
      WRITE (6, 916) 'C', 3, A_C(3)
      STOP
  900 FORMAT ('CASE ', I2)
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
      END
