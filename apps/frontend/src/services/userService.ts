import { api } from '@/boot/axios'
import { AxiosError } from 'axios'

export interface CreateUserRequest {
  login: string
  display_name: string
}

export interface UserResponse {
  id: string
  login: string
  display_name: string
}

export interface ApiErrorResponse {
  code: string
  message: string
}

export type Result<T> =
    | { data: T; error: null }
    | { data: null; error: ApiErrorResponse }

export const userService = {
  async createUser(login: string, displayName: string): Promise<Result<UserResponse>> {
    const payload: CreateUserRequest = {
      login,
      display_name: displayName,
    }

    try {
      const response = await api.post('/users', payload)
      return { data: response.data, error: null }
    } catch (err) {
      return { data: null, error: extractApiError(err) }
    }
  },

  async getUserByLogin(login: string): Promise<Result<UserResponse>> {
    try {
      const response = await api.get(`/users/by-login/${encodeURIComponent(login)}`)
      return { data: response.data, error: null }
    } catch (err) {
      return { data: null, error: extractApiError(err) }
    }
  },
}


function extractApiError(err: unknown): ApiErrorResponse {
  if (err instanceof AxiosError && err.response?.data) {
    return err.response.data as ApiErrorResponse
  }

  return {
    code: 'UNKNOWN_ERROR',
    message: 'Une erreur inattendue est survenue',
  }
}