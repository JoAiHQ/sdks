import { describe, expect, it } from '@jest/globals'
import type { CourseContent } from '@joai/core'
import { CoursesResource } from './courses'

const content: CourseContent = {
  title: { en: 'Course' },
  description: { en: 'Description' },
  summary: { en: 'Summary' },
  sections: [],
}

describe('CoursesResource', () => {
  it('lists, loads and authors courses', () => {
    const http = { get: jest.fn(), post: jest.fn(), patch: jest.fn(), delete: jest.fn() }
    const courses = new CoursesResource(http as any)

    courses.list({ team: 'city', status: 'published', search: 'tower' })
    courses.get('course/1')
    courses.create({ team: 'city', slug: 'tower', content, productIds: ['p1'] })
    courses.update('course/1', { content, productIds: ['p1'] })
    courses.publish('course/1')
    courses.archive('course/1')
    courses.delete('course/1')

    expect(http.get).toHaveBeenCalledWith('courses?team=city&status=published&search=tower')
    expect(http.get).toHaveBeenCalledWith('courses/course%2F1')
    expect(http.post).toHaveBeenCalledWith('courses', { team: 'city', slug: 'tower', content, productIds: ['p1'] })
    expect(http.patch).toHaveBeenCalledWith('courses/course%2F1', { content, productIds: ['p1'] })
    expect(http.post).toHaveBeenCalledWith('courses/course%2F1/publish', {})
    expect(http.post).toHaveBeenCalledWith('courses/course%2F1/archive', {})
    expect(http.delete).toHaveBeenCalledWith('courses/course%2F1')
  })

  it('handles videos, enrollments, playback and progress', () => {
    const http = { get: jest.fn(), post: jest.fn(), patch: jest.fn(), put: jest.fn(), delete: jest.fn() }
    const courses = new CoursesResource(http as any)

    courses.createVideo({ team: 'city', filename: 'a.mp4', mimeType: 'video/mp4' })
    courses.getVideo('video/1')
    courses.deleteVideo('video/1', true)
    courses.completeFakeUpload('video/1')
    courses.enrollments({ team: 'city' })
    courses.showEnrollment('enroll/1')
    courses.courseEnrollments('course/1', { limit: 10 })
    courses.createEnrollment('course/1', { contactId: 'contact/1', ttlDays: 30 })
    courses.updateEnrollment('enroll/1', { status: 'revoked' })
    courses.revokeEnrollment('enroll/1')
    courses.playback('enroll/1', 'lesson/1')
    courses.updateProgress('enroll/1', 'lesson/1', { positionSeconds: 12, percent: 50, completed: false })

    expect(http.post).toHaveBeenCalledWith('course-videos', { team: 'city', filename: 'a.mp4', mimeType: 'video/mp4' })
    expect(http.get).toHaveBeenCalledWith('course-videos/video%2F1')
    expect(http.delete).toHaveBeenCalledWith('course-videos/video%2F1?force=1')
    expect(http.post).toHaveBeenCalledWith('course-videos/video%2F1/fake-upload', {})
    expect(http.get).toHaveBeenCalledWith('course-enrollments?team=city')
    expect(http.get).toHaveBeenCalledWith('course-enrollments/enroll%2F1')
    expect(http.get).toHaveBeenCalledWith('courses/course%2F1/enrollments?limit=10')
    expect(http.post).toHaveBeenCalledWith('courses/course%2F1/enrollments', { contactId: 'contact/1', ttlDays: 30 })
    expect(http.patch).toHaveBeenCalledWith('course-enrollments/enroll%2F1', { status: 'revoked' })
    expect(http.delete).toHaveBeenCalledWith('course-enrollments/enroll%2F1')
    expect(http.post).toHaveBeenCalledWith('course-enrollments/enroll%2F1/lessons/lesson%2F1/playback', {})
    expect(http.put).toHaveBeenCalledWith('course-enrollments/enroll%2F1/lessons/lesson%2F1/progress', {
      positionSeconds: 12,
      percent: 50,
      completed: false,
    })
  })
})
