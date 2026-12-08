      PROGRAM DCRODR
C     Auto-generated bit-exact parity driver for DCROSS (Rusty Etch).
      DOUBLE PRECISION A_X(3)
      DOUBLE PRECISION A_Y(3)
      DOUBLE PRECISION A_Z(3)
      INTEGER IDX_K
C     ---- CASE 1 ----
      DO 101 IDX_K = 1, 3
         A_X(IDX_K) = 0.0D0
  101 CONTINUE
      A_X(1) = -0.500000D0
      A_X(2) = -2.000000D0
      A_X(3) = -2.750000D0
      DO 102 IDX_K = 1, 3
         A_Y(IDX_K) = 0.0D0
  102 CONTINUE
      A_Y(1) = 0.500000D0
      A_Y(2) = 3.750000D0
      A_Y(3) = 0.750000D0
      DO 103 IDX_K = 1, 3
         A_Z(IDX_K) = 0.0D0
  103 CONTINUE
      A_Z(1) = -2.500000D0
      A_Z(2) = 3.000000D0
      A_Z(3) = 0.750000D0
      CALL DCROSS(A_X, A_Y, A_Z)
      WRITE (6, 900) 1
      WRITE (6, 916) 'Z', 1, A_Z(1)
      WRITE (6, 916) 'Z', 2, A_Z(2)
      WRITE (6, 916) 'Z', 3, A_Z(3)
C     ---- CASE 2 ----
      DO 104 IDX_K = 1, 3
         A_X(IDX_K) = 0.0D0
  104 CONTINUE
      A_X(1) = 0.000000D0
      A_X(2) = 0.000000D0
      A_X(3) = 0.000000D0
      DO 105 IDX_K = 1, 3
         A_Y(IDX_K) = 0.0D0
  105 CONTINUE
      A_Y(1) = 0.000000D0
      A_Y(2) = 0.000000D0
      A_Y(3) = 0.000000D0
      DO 106 IDX_K = 1, 3
         A_Z(IDX_K) = 0.0D0
  106 CONTINUE
      A_Z(1) = 0.000000D0
      A_Z(2) = 0.000000D0
      A_Z(3) = 0.000000D0
      CALL DCROSS(A_X, A_Y, A_Z)
      WRITE (6, 900) 2
      WRITE (6, 916) 'Z', 1, A_Z(1)
      WRITE (6, 916) 'Z', 2, A_Z(2)
      WRITE (6, 916) 'Z', 3, A_Z(3)
C     ---- CASE 3 ----
      DO 107 IDX_K = 1, 3
         A_X(IDX_K) = 0.0D0
  107 CONTINUE
      A_X(1) = -1.750000D0
      A_X(2) = -0.750000D0
      A_X(3) = 0.500000D0
      DO 108 IDX_K = 1, 3
         A_Y(IDX_K) = 0.0D0
  108 CONTINUE
      A_Y(1) = -0.250000D0
      A_Y(2) = -0.500000D0
      A_Y(3) = 1.500000D0
      DO 109 IDX_K = 1, 3
         A_Z(IDX_K) = 0.0D0
  109 CONTINUE
      A_Z(1) = -0.500000D0
      A_Z(2) = -3.500000D0
      A_Z(3) = -2.250000D0
      CALL DCROSS(A_X, A_Y, A_Z)
      WRITE (6, 900) 3
      WRITE (6, 916) 'Z', 1, A_Z(1)
      WRITE (6, 916) 'Z', 2, A_Z(2)
      WRITE (6, 916) 'Z', 3, A_Z(3)
      STOP
  900 FORMAT ('CASE ', I2)
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
      END
